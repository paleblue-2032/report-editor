package main

import (
	"archive/zip"
	"bytes"
	"encoding/base64"
	"fmt"
	"io"
	"regexp"
	"strconv"
	"strings"

	"report-editor/internal/model"
)

var (
	nsW  = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
	nsM  = "http://schemas.openxmlformats.org/officeDocument/2006/math"
	nsR  = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
	nsA  = "http://schemas.openxmlformats.org/drawingml/2006/main"
	nsWP = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
	nsPKG = "http://schemas.openxmlformats.org/package/2006/relationships"
)

func importDocx(data []byte) (*model.Doc, error) {
	zr, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		return nil, err
	}
	files := map[string]*zip.File{}
	for _, f := range zr.File {
		files[f.Name] = f
	}
	readZip := func(name string) ([]byte, error) {
		f, ok := files[name]
		if !ok {
			return nil, fmt.Errorf("missing %s", name)
		}
		rc, err := f.Open()
		if err != nil {
			return nil, err
		}
		defer rc.Close()
		return io.ReadAll(rc)
	}
	docXML, err := readZip("word/document.xml")
	if err != nil {
		return nil, err
	}
	relsXML, _ := readZip("word/_rels/document.xml.rels")

	rels := parseRelationships(relsXML)
	doc := &model.Doc{Version: 1}
	blocks, meta, title, subtitle := parseDocument(docXML, rels, files)
	doc.Blocks = blocks
	doc.Meta = meta
	doc.Title = title
	doc.Subtitle = subtitle
	return doc, nil
}

func parseRelationships(data []byte) map[string]string {
	out := map[string]string{}
	re := regexp.MustCompile(`<Relationship\b[^>]*>`)
	attrRe := regexp.MustCompile(`(\w+)="([^"]*)"`)
	for _, tag := range re.FindAllString(string(data), -1) {
		attrs := map[string]string{}
		for _, m := range attrRe.FindAllStringSubmatch(tag, -1) {
			attrs[m[1]] = m[2]
		}
		if attrs["Id"] != "" && attrs["Target"] != "" {
			out[attrs["Id"]] = attrs["Target"]
		}
	}
	return out
}

type rawPara struct {
	style string
	text  string
	runs  []rawRun
	hasImg bool
	imgRel string
	imgW   int
	imgH   int
	jc     string
	inTbl  bool
}

type rawRun struct {
	text   string
	italic bool
	bold   bool
	autoNr bool
}

var (
	rePara     = regexp.MustCompile(`(?s)<w:p\b[^>]*>(.*?)</w:p>`)
	rePPr      = regexp.MustCompile(`(?s)<w:pPr>(.*?)</w:pPr>`)
	reStyle    = regexp.MustCompile(`<w:pStyle w:val="([^"]*)"`)
	reRun      = regexp.MustCompile(`(?s)<w:r\b[^>]*>(.*?)</w:r>`)
	reText     = regexp.MustCompile(`(?s)<w:t\b[^>]*>(.*?)</w:t>`)
	reBreak    = regexp.MustCompile(`<w:br\b[^>]*type="page"`)
	reDraw     = regexp.MustCompile(`(?s)<w:drawing>(.*?)</w:drawing>`)
	reExtent   = regexp.MustCompile(`<wp:extent cx="(\d+)" cy="(\d+)"`)
	reEmbed    = regexp.MustCompile(`r:embed="([^"]*)"`)
	reJc       = regexp.MustCompile(`<w:jc w:val="([^"]*)"`)
	reItalic   = regexp.MustCompile(`<w:i/>`)
	reBold     = regexp.MustCompile(`<w:b/>`)
	reOMath    = regexp.MustCompile(`(?s)<m:oMath\b[^>]*>(.*?)</m:oMath>`)
)

func parseDocument(docXML []byte, rels map[string]string, files map[string]*zip.File) ([]model.Block, model.Meta, string, string) {
	s := string(docXML)
	// Only the body matters.
	if i := strings.Index(s, "<w:body>"); i >= 0 {
		s = s[i+len("<w:body>"):]
	}
	if i := strings.LastIndex(s, "</w:body>"); i >= 0 {
		s = s[:i]
	}
	var blocks []model.Block
	var meta model.Meta
	var titleLines []string
	coverPhase := true
	figCount := 0
	tblCaptionPending := false

	tokens := tokenizeBody(s)
	for _, tok := range tokens {
		if strings.HasPrefix(tok, "<w:tbl>") {
			if tbl, ok := parseTable(tok, rels, files); ok {
				tbl.ID = model.NewBlock(model.TypeTable).ID
				tbl.Label = fmt.Sprintf("表%d", tblCounter(&blocks)+1)
				blocks = append(blocks, tbl)
			}
			tblCaptionPending = false
			continue
		}
		p := parseParagraph(tok, rels, files)
		if p.hasImg {
			figCount++
			w := float64(p.imgW) / 360000
			img := ""
			if target, ok := rels[p.imgRel]; ok {
				img = loadMedia(target, files)
			}
			blk := model.Block{ID: model.NewBlock(model.TypeFigure).ID, Type: model.TypeFigure, Image: img, WidthCm: w}
			// The following paragraph is usually the caption.
			blocks = append(blocks, blk)
			coverPhase = false
			continue
		}
		text := strings.TrimSpace(p.text)
		if p.style == "a3" {
			if text != "" {
				titleLines = append(titleLines, text)
			}
			continue
		}
		if coverPhase {
			if strings.HasPrefix(text, "実験日") {
				meta.ExperimentDate = afterColon(text)
				continue
			}
			if strings.HasPrefix(text, "提出日") {
				meta.SubmitDate = afterColon(text)
				continue
			}
			if strings.HasPrefix(text, "氏名") {
				meta.Name = afterColon(text)
				continue
			}
			if strings.HasPrefix(text, "学籍番号") {
				meta.StudentID = afterColon(text)
				continue
			}
			if text == "" {
				continue
			}
			coverPhase = false
		}
		if p.style == "1" {
			blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeH1).ID, Type: model.TypeH1, Content: parseRuns(p, true)})
			continue
		}
		if text == "" {
			if m := reOMath.FindStringSubmatch(tok); m != nil {
				if tex := ommlToTeX(m[1]); tex != "" {
					blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeEquation).ID, Type: model.TypeEquation, Content: model.RichText{{Math: tex}}})
				}
			}
			continue
		}
		// Figure captions directly after an image block.
		if len(blocks) > 0 && blocks[len(blocks)-1].Type == model.TypeFigure && strings.HasPrefix(text, "図") {
			label, rest := splitLabelAndCaption(text, "図")
			blocks[len(blocks)-1].Label = label
			blocks[len(blocks)-1].Caption = rest
			continue
		}
		if tblCaptionPending {
			if len(blocks) > 0 && blocks[len(blocks)-1].Type == model.TypeTable {
				label, rest := splitLabelAndCaption(text, "表")
				blocks[len(blocks)-1].Label = label
				blocks[len(blocks)-1].Caption = rest
			}
			tblCaptionPending = false
			continue
		}
		if isSubsection(text) {
			blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeH2).ID, Type: model.TypeH2, Content: parseRuns(p, true)})
			continue
		}
		if strings.HasPrefix(text, "・") {
			blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeBullet).ID, Type: model.TypeBullet, Content: model.RichText{{Text: strings.TrimPrefix(text, "・")}}})
			continue
		}
		if strings.HasPrefix(text, "（") && strings.Contains(text, "）") {
			blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeList).ID, Type: model.TypeList, Content: model.RichText{{Text: stripListMarker(text)}}})
			continue
		}
		blocks = append(blocks, model.Block{ID: model.NewBlock(model.TypeP).ID, Type: model.TypeP, Content: parseRuns(p, false)})
	}

	title := ""
	subtitle := ""
	if len(titleLines) > 0 {
		title = titleLines[0]
	}
	if len(titleLines) > 1 {
		subtitle = strings.Join(titleLines[1:], " ")
	}
	return blocks, meta, title, subtitle
}

func tblCounter(blocks *[]model.Block) int {
	n := 0
	for _, b := range *blocks {
		if b.Type == model.TypeTable {
			n++
		}
	}
	return n
}

// stripListMarker removes an existing "（1）" prefix so auto-numbering does not
// produce "（3） （3） ...".
func stripListMarker(s string) string {
	re := regexp.MustCompile(`^\s*（\d+）\s*`)
	return strings.TrimSpace(re.ReplaceAllString(s, ""))
}

// splitLabelAndCaption splits "図6a　R = 100 [Ω]..." into ("図6a", "R = 100 [Ω]...").
func splitLabelAndCaption(s, kind string) (string, string) {
	re := regexp.MustCompile(`^(` + regexp.QuoteMeta(kind) + `\s*[0-9]+[a-zA-Z]?)\s*`)
	m := re.FindStringSubmatch(s)
	if m == nil {
		return "", strings.TrimSpace(s)
	}
	return strings.TrimSpace(m[1]), strings.TrimSpace(s[len(m[0]):])
}

func afterColon(s string) string {
	for _, sep := range []string{"：", ":"} {
		if i := strings.Index(s, sep); i >= 0 {
			return strings.TrimSpace(s[i+len(sep):])
		}
	}
	return strings.TrimSpace(s)
}

func isSubsection(text string) bool {
	re := regexp.MustCompile(`^\d+\.\d+\s`)
	return re.MatchString(text)
}

func tokenizeBody(s string) []string {
	var out []string
	i := 0
	for i < len(s) {
		pIdx := indexTag(s, "<w:p", i)
		tIdx := strings.Index(s[i:], "<w:tbl>")
		if tIdx >= 0 {
			tIdx += i
		}
		if pIdx < 0 && tIdx < 0 {
			break
		}
		useTbl := tIdx >= 0 && (pIdx < 0 || tIdx < pIdx)
		if useTbl {
			end := findClose(s, tIdx, "w:tbl")
			if end < 0 {
				break
			}
			out = append(out, s[tIdx:end])
			i = end
			continue
		}
		end := findClose(s, pIdx, "w:p")
		if end < 0 {
			break
		}
		out = append(out, s[pIdx:end])
		i = end
	}
	return out
}

// indexTag finds the next start tag that is either "<tag>" or "<tag ...>".
func indexTag(s, tag string, from int) int {
	for {
		idx := strings.Index(s[from:], tag)
		if idx < 0 {
			return -1
		}
		idx += from
		next := byte(' ')
		if idx+len(tag) < len(s) {
			next = s[idx+len(tag)]
		}
		if next == ' ' || next == '>' || next == '\t' || next == '\n' || next == '\r' || next == '/' {
			return idx
		}
		from = idx + len(tag)
	}
}

// findClose returns the index just past the matching close tag. Nested same-name
// elements are counted, and "<w:pPr>" is never mistaken for "<w:p>".
func findClose(s string, start int, tag string) int {
	open := "<" + tag
	closeTag := "</" + tag + ">"
	if tagEnd := tagCloseIndex(s, start); tagEnd >= 0 && s[tagEnd-2] == '/' {
		return tagEnd
	}
	depth := 0
	i := start
	for i < len(s) {
		next := indexTag(s, open, i)
		nextClose := strings.Index(s[i:], closeTag)
		if nextClose < 0 {
			return -1
		}
		nextClose += i
		if next >= 0 && next < nextClose {
			// Self-closing starts do not open a new level.
			if end := tagCloseIndex(s, next); end >= 0 && s[end-2] == '/' {
				i = end
				continue
			}
			depth++
			i = next + len(open)
			continue
		}
		depth--
		i = nextClose + len(closeTag)
		if depth <= 0 {
			return i
		}
	}
	return -1
}

// tagCloseIndex returns the index just past the '>' of the start tag at start.
func tagCloseIndex(s string, start int) int {
	i := strings.IndexByte(s[start:], '>')
	if i < 0 {
		return -1
	}
	return start + i + 1
}

func parseParagraph(chunk string, rels map[string]string, files map[string]*zip.File) rawPara {
	p := rawPara{}
	if m := rePPr.FindStringSubmatch(chunk); m != nil {
		if sm := reStyle.FindStringSubmatch(m[1]); sm != nil {
			p.style = sm[1]
		}
		if jm := reJc.FindStringSubmatch(m[1]); jm != nil {
			p.jc = jm[1]
		}
	}
	if m := reDraw.FindStringSubmatch(chunk); m != nil {
		p.hasImg = true
		if em := reExtent.FindStringSubmatch(m[1]); em != nil {
			p.imgW, _ = strconv.Atoi(em[1])
			p.imgH, _ = strconv.Atoi(em[2])
		}
		if rm := reEmbed.FindStringSubmatch(m[1]); rm != nil {
			p.imgRel = rm[1]
		}
	}
	for _, rm := range reRun.FindAllStringSubmatch(chunk, -1) {
		inner := rm[1]
		txt := ""
		for _, tm := range reText.FindAllStringSubmatch(inner, -1) {
			txt += htmlUnescape(tm[1])
		}
		p.runs = append(p.runs, rawRun{text: txt, italic: reItalic.MatchString(inner), bold: reBold.MatchString(inner), autoNr: false})
		p.text += txt
	}
	return p
}

func parseRuns(p rawPara, dropLeadingNumber bool) model.RichText {
	var rt model.RichText
	text := p.text
	if dropLeadingNumber {
		text = stripLeadingNumber(text)
	}
	if text == "" {
		return rt
	}
	rt = append(rt, model.Run{Text: text})
	return rt
}

func stripLeadingNumber(s string) string {
	re := regexp.MustCompile(`^\s*\d+(\.\d+)?\.?\s*`)
	return re.ReplaceAllString(s, "")
}

func parseTable(chunk string, rels map[string]string, files map[string]*zip.File) (model.Block, bool) {
	rows := regexp.MustCompile(`(?s)<w:tr\b[^>]*>(.*?)</w:tr>`).FindAllStringSubmatch(chunk, -1)
	if len(rows) == 0 {
		return model.Block{}, false
	}
	var data [][]model.RichText
	for _, row := range rows {
		cells := regexp.MustCompile(`(?s)<w:tc\b[^>]*>(.*?)</w:tc>`).FindAllStringSubmatch(row[1], -1)
		var cellsRT []model.RichText
		for _, c := range cells {
			text := ""
			for _, tm := range reText.FindAllStringSubmatch(c[1], -1) {
				text += htmlUnescape(tm[1])
			}
			var rt model.RichText
			if strings.TrimSpace(text) != "" {
				rt = model.RichText{{Text: text}}
			}
			cellsRT = append(cellsRT, rt)
		}
		data = append(data, cellsRT)
	}
	return model.Block{Type: model.TypeTable, Rows: data, HasHeader: true}, true
}

func loadMedia(target string, files map[string]*zip.File) string {
	name := "word/" + strings.TrimPrefix(target, "/")
	f, ok := files[name]
	if !ok {
		return ""
	}
	rc, err := f.Open()
	if err != nil {
		return ""
	}
	defer rc.Close()
	data, err := io.ReadAll(rc)
	if err != nil {
		return ""
	}
	mime := "image/png"
	lower := strings.ToLower(name)
	if strings.HasSuffix(lower, ".jpg") || strings.HasSuffix(lower, ".jpeg") {
		mime = "image/jpeg"
	} else if strings.HasSuffix(lower, ".gif") {
		mime = "image/gif"
	}
	return "data:" + mime + ";base64," + base64.StdEncoding.EncodeToString(data)
}

func htmlUnescape(s string) string {
	r := strings.NewReplacer("&amp;", "&", "&lt;", "<", "&gt;", ">", "&quot;", `"`, "&apos;", "'")
	return r.Replace(s)
}
