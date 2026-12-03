package docx

import (
	"archive/zip"
	"bytes"
	"embed"
	"encoding/base64"
	"fmt"
	"image"
	_ "image/gif"
	_ "image/jpeg"
	_ "image/png"
	"strings"

	"report-editor/internal/mathx"
	"report-editor/internal/model"
)

//go:embed base/*.xml
var baseFS embed.FS

// Result is an exported docx package.
type Result struct {
	Data []byte
}

type writer struct {
	doc        *model.Doc
	labels     map[string]string
	body       strings.Builder
	rels       strings.Builder
	media      []mediaFile
	nextRel    int
	nextDocPr  int
	figCount   int
	tblCount   int
}

type mediaFile struct {
	name string
	data []byte
}

func Export(doc *model.Doc) (*Result, error) {
	w := &writer{doc: doc, labels: model.Labels(doc), nextRel: 20, nextDocPr: 1000}
	w.renderBody()
	return w.packageDocx()
}

func (w *writer) addImage(dataURL string) (rid string, cx, cy int, err error) {
	mime, b64, ok := splitDataURL(dataURL)
	if !ok {
		return "", 0, 0, fmt.Errorf("invalid image data URL")
	}
	raw, err := base64.StdEncoding.DecodeString(b64)
	if err != nil {
		return "", 0, 0, err
	}
	ext := "png"
	if strings.Contains(mime, "jpeg") || strings.Contains(mime, "jpg") {
		ext = "jpeg"
	} else if strings.Contains(mime, "gif") {
		ext = "gif"
	}
	cfg, _, err := image.DecodeConfig(bytes.NewReader(raw))
	if err != nil {
		return "", 0, 0, err
	}
	w.nextRel++
	rid = fmt.Sprintf("rId%d", w.nextRel)
	w.nextDocPr++
	name := fmt.Sprintf("image%d.%s", len(w.media)+1, ext)
	w.media = append(w.media, mediaFile{name: name, data: raw})
	w.rels.WriteString(fmt.Sprintf(
		`<Relationship Id="%s" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/%s"/>`,
		rid, name))
	// Default size: 15cm wide unless the writer overrides.
	cx = int(15.0 * 360000)
	cy = int(float64(cfg.Height) / float64(cfg.Width) * 15.0 * 360000)
	return rid, cx, cy, nil
}

func splitDataURL(s string) (mime, b64 string, ok bool) {
	if !strings.HasPrefix(s, "data:") {
		return "", "", false
	}
	comma := strings.IndexByte(s, ',')
	if comma < 0 {
		return "", "", false
	}
	head := s[5:comma]
	semi := strings.IndexByte(head, ';')
	if semi < 0 {
		return "", "", false
	}
	return head[:semi], s[comma+1:], true
}

func (w *writer) renderBody() {
	d := w.doc
	w.body.WriteString(coverXML(d))

	for _, b := range d.Blocks {
		switch b.Type {
		case model.TypeH1:
			w.body.WriteString(headingXML(1, w.labels[b.ID], b.Content))
		case model.TypeH2:
			w.body.WriteString(headingXML(2, w.labels[b.ID], b.Content))
		case model.TypeP:
			w.body.WriteString(paragraphXML(b.Content))
		case model.TypeList:
			w.body.WriteString(listXML(w.labels[b.ID], b.Content))
		case model.TypeBullet:
			w.body.WriteString(bulletXML(b.Content))
		case model.TypeEquation:
			w.body.WriteString(equationParaXML(mathx.Parse(b.Content.MathSource())))
		case model.TypeFigure:
			w.figCount++
			w.body.WriteString(w.figureXML(b))
		case model.TypeTable:
			w.tblCount++
			w.body.WriteString(w.tableXML(b))
		case model.TypePageBreak:
			w.body.WriteString(`<w:p><w:r><w:br w:type="page"/></w:r></w:p>`)
		}
	}
	w.body.WriteString(`<w:sectPr><w:footerReference w:type="default" r:id="rId16"/>` +
		`<w:pgSz w:w="11906" w:h="16838"/>` +
		`<w:pgMar w:top="1985" w:right="1701" w:bottom="1701" w:left="1701" w:header="851" w:footer="992" w:gutter="0"/>` +
		`<w:pgNumType w:start="1"/><w:cols w:space="425"/><w:docGrid w:type="lines" w:linePitch="360"/></w:sectPr></w:body>`)
}

func (w *writer) figureXML(b model.Block) string {
	rid, cx, cy, err := w.addImage(b.Image)
	if err != nil {
		return paragraphXML(model.RichText{{Text: "画像を読み込めませんでした"}})
	}
	if b.WidthCm > 0 {
		cx = int(b.WidthCm * 360000)
		cy = int(float64(cy) / (15.0 * 360000) * float64(cx))
	}
	caption := model.CaptionText(firstNonEmpty(b.Label, w.labels[b.ID]), b.Caption)
	docPr := w.nextDocPr
	var sb strings.Builder
	sb.WriteString(`<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr>`)
	sb.WriteString(`<w:r><w:rPr><w:noProof/></w:rPr>`)
	sb.WriteString(fmt.Sprintf(`<w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="%d" cy="%d"/>`, cx, cy))
	sb.WriteString(`<wp:effectExtent l="0" t="0" r="0" b="0"/>`)
	sb.WriteString(fmt.Sprintf(`<wp:docPr id="%d" name="図 %d"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>`, docPr, w.figCount))
	sb.WriteString(`<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic>`)
	sb.WriteString(`<pic:nvPicPr><pic:cNvPr id="0" name=""/><pic:cNvPicPr/></pic:nvPicPr>`)
	sb.WriteString(fmt.Sprintf(`<pic:blipFill><a:blip r:embed="%s"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>`, rid))
	sb.WriteString(fmt.Sprintf(`<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="%d" cy="%d"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr>`, cx, cy))
	sb.WriteString(`</pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>`)
	if caption != "" {
		sb.WriteString(`<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr>`)
		sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(caption) + `</w:t></w:r></w:p>`)
	}
	return sb.String()
}

func (w *writer) tableXML(b model.Block) string {
	caption := model.CaptionText(firstNonEmpty(b.Label, w.labels[b.ID]), b.Caption)
	var sb strings.Builder
	if caption != "" {
		sb.WriteString(`<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr>`)
		sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(caption) + `</w:t></w:r></w:p>`)
	}
	cols := 0
	for _, row := range b.Rows {
		if len(row) > cols {
			cols = len(row)
		}
	}
	if cols == 0 {
		return sb.String()
	}
	const width = 9200
	colW := width / cols
	sb.WriteString(`<w:tbl><w:tblPr><w:tblStyle w:val="af0"/><w:tblW w:w="0" w:type="auto"/><w:tblInd w:w="600" w:type="dxa"/><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/></w:tblPr><w:tblGrid>`)
	for i := 0; i < cols; i++ {
		sb.WriteString(fmt.Sprintf(`<w:gridCol w:w="%d"/>`, colW))
	}
	sb.WriteString(`</w:tblGrid>`)
	for ri, row := range b.Rows {
		sb.WriteString(`<w:tr>`)
		isHeader := b.HasHeader && ri == 0
		for ci := 0; ci < cols; ci++ {
			sb.WriteString(`<w:tc><w:tcPr>`)
			sb.WriteString(fmt.Sprintf(`<w:tcW w:w="%d" w:type="dxa"/>`, colW))
			if isHeader {
				sb.WriteString(`<w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/>`)
			}
			sb.WriteString(`<w:vAlign w:val="center"/></w:tcPr>`)
			sb.WriteString(`<w:p><w:pPr><w:jc w:val="center"/></w:pPr>`)
			if ci < len(row) && !row[ci].Empty() {
				for _, r := range row[ci] {
					sb.WriteString(runXML(r, isHeader))
				}
			}
			sb.WriteString(`</w:p></w:tc>`)
		}
		sb.WriteString(`</w:tr>`)
	}
	sb.WriteString(`</w:tbl>`)
	sb.WriteString(`<w:p><w:pPr><w:spacing w:after="0"/></w:pPr></w:p>`)
	return sb.String()
}

func (w *writer) packageDocx() (*Result, error) {
	var buf bytes.Buffer
	zw := zip.NewWriter(&buf)

	write := func(name, content string) error {
		f, err := zw.Create(name)
		if err != nil {
			return err
		}
		_, err = f.Write([]byte(content))
		return err
	}

	if err := write("[Content_Types].xml", contentTypes(len(w.media))); err != nil {
		return nil, err
	}
	if err := write("_rels/.rels", rootRels); err != nil {
		return nil, err
	}
	parts := map[string]string{
		"word/styles.xml":      "base/styles.xml",
		"word/settings.xml":    "base/settings.xml",
		"word/numbering.xml":   "base/numbering.xml",
		"word/fontTable.xml":   "base/fontTable.xml",
		"word/webSettings.xml": "base/webSettings.xml",
		"word/footer1.xml":     "base/footer1.xml",
		"word/theme/theme1.xml": "base/theme1.xml",
		"word/footnotes.xml":   "base/footnotes.xml",
		"word/endnotes.xml":    "base/endnotes.xml",
	}
	for dst, src := range parts {
		data, err := baseFS.ReadFile(src)
		if err != nil {
			return nil, err
		}
		if err := write(dst, string(data)); err != nil {
			return nil, err
		}
	}

	doc := documentHeader + w.body.String() + `</w:document>`
	if err := write("word/document.xml", doc); err != nil {
		return nil, err
	}
	if err := write("word/_rels/document.xml.rels", `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">`+
		`<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>`+
		`<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>`+
		`<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/>`+
		`<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/webSettings" Target="webSettings.xml"/>`+
		`<Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/fontTable" Target="fontTable.xml"/>`+
		`<Relationship Id="rId16" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>`+
		`<Relationship Id="rId17" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>`+
		`<Relationship Id="rId18" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes" Target="footnotes.xml"/>`+
		`<Relationship Id="rId19" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/endnotes" Target="endnotes.xml"/>`+
		w.rels.String()+
		`</Relationships>`); err != nil {
		return nil, err
	}
	for _, m := range w.media {
		f, err := zw.Create("word/media/" + m.name)
		if err != nil {
			return nil, err
		}
		if _, err := f.Write(m.data); err != nil {
			return nil, err
		}
	}
	if err := write("docProps/core.xml", coreProps); err != nil {
		return nil, err
	}
	if err := write("docProps/app.xml", appProps); err != nil {
		return nil, err
	}
	if err := zw.Close(); err != nil {
		return nil, err
	}
	return &Result{Data: buf.Bytes()}, nil
}

func firstNonEmpty(values ...string) string {
	for _, v := range values {
		if strings.TrimSpace(v) != "" {
			return v
		}
	}
	return ""
}

func escapeXML(s string) string {
	r := strings.NewReplacer("&", "&amp;", "<", "&lt;", ">", "&gt;", `"`, "&quot;")
	return r.Replace(s)
}

func contentTypes(mediaCount int) string {
	var sb strings.Builder
	sb.WriteString(`<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">`)
	sb.WriteString(`<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>`)
	sb.WriteString(`<Default Extension="xml" ContentType="application/xml"/>`)
	sb.WriteString(`<Default Extension="png" ContentType="image/png"/>`)
	sb.WriteString(`<Default Extension="jpeg" ContentType="image/jpeg"/>`)
	sb.WriteString(`<Default Extension="gif" ContentType="image/gif"/>`)
	overrides := map[string]string{
		"/word/document.xml":       "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
		"/word/styles.xml":         "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml",
		"/word/settings.xml":       "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml",
		"/word/webSettings.xml":    "application/vnd.openxmlformats-officedocument.wordprocessingml.webSettings+xml",
		"/word/numbering.xml":      "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml",
		"/word/fontTable.xml":      "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml",
		"/word/footer1.xml":        "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
		"/word/footnotes.xml":      "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml",
		"/word/endnotes.xml":       "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml",
		"/word/theme/theme1.xml":   "application/vnd.openxmlformats-officedocument.theme+xml",
		"/docProps/core.xml":       "application/vnd.openxmlformats-package.core-properties+xml",
		"/docProps/app.xml":        "application/vnd.openxmlformats-officedocument.extended-properties+xml",
	}
	for part, ct := range overrides {
		sb.WriteString(fmt.Sprintf(`<Override PartName="%s" ContentType="%s"/>`, part, ct))
	}
	sb.WriteString(`</Types>`)
	return sb.String()
}

const documentHeader = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:w10="urn:schemas-microsoft-com:office:word" xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:wpi="http://schemas.microsoft.com/office/word/2010/wordprocessingInk" xmlns:wne="http://schemas.microsoft.com/office/word/2006/wordml" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:wp14="http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing" mc:Ignorable="w14 w15 wp14"><w:body>`

const rootRels = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>`

const coreProps = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:creator>report-editor</dc:creator><cp:lastModifiedBy>report-editor</cp:lastModifiedBy></cp:coreProperties>`

const appProps = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Application>report-editor</Application></Properties>`
