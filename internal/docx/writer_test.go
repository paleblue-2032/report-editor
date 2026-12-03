package docx

import (
	"archive/zip"
	"bytes"
	"io"
	"strings"
	"testing"

	"report-editor/internal/model"
)

func sampleDoc() *model.Doc {
	return &model.Doc{
		Version:  1,
		Title:    "テストレポート",
		Subtitle: "サブタイトル",
		Meta: model.Meta{
			ExperimentDate: "2026年12月1日",
			SubmitDate:     "2026年12月3日",
			Name:           "丸山皓世",
			StudentID:      "2411237",
		},
		Blocks: []model.Block{
			{ID: "h1", Type: model.TypeH1, Content: model.RichText{{Text: "目的"}}},
			{ID: "p", Type: model.TypeP, Content: model.RichText{{Text: "本文"}}},
			{ID: "list", Type: model.TypeList, Content: model.RichText{{Text: "項目"}}},
			{ID: "eq", Type: model.TypeEquation, Content: model.RichText{{Math: `\frac{a}{b}`}}},
			{
				ID: "tbl", Type: model.TypeTable, HasHeader: true,
				Rows: [][]model.RichText{
					{{{Text: "A"}}, {{Text: "B"}}},
					{{{Text: "1"}}, {{Text: "2"}}},
				},
			},
		},
	}
}

func TestExportValidZip(t *testing.T) {
	res, err := Export(sampleDoc())
	if err != nil {
		t.Fatal(err)
	}
	zr, err := zip.NewReader(bytes.NewReader(res.Data), int64(len(res.Data)))
	if err != nil {
		t.Fatal(err)
	}
	names := map[string]bool{}
	for _, f := range zr.File {
		names[f.Name] = true
	}
	for _, want := range []string{"[Content_Types].xml", "word/document.xml", "word/styles.xml", "word/_rels/document.xml.rels"} {
		if !names[want] {
			t.Fatalf("missing %s", want)
		}
	}
}

func TestExportContainsContent(t *testing.T) {
	res, err := Export(sampleDoc())
	if err != nil {
		t.Fatal(err)
	}
	zr, _ := zip.NewReader(bytes.NewReader(res.Data), int64(len(res.Data)))
	var doc string
	for _, f := range zr.File {
		if f.Name == "word/document.xml" {
			rc, _ := f.Open()
			data, _ := io.ReadAll(rc)
			rc.Close()
			doc = string(data)
		}
	}
	for _, want := range []string{"テストレポート", "目的", "<m:f>", "<w:tbl>", "（1）"} {
		if !strings.Contains(doc, want) {
			t.Fatalf("document.xml missing %q", want)
		}
	}
}

func TestLabels(t *testing.T) {
	doc := sampleDoc()
	labels := model.Labels(doc)
	if labels["h1"] != "1." {
		t.Errorf("h1 label = %q", labels["h1"])
	}
	if labels["list"] != "（1）" {
		t.Errorf("list label = %q", labels["list"])
	}
	if labels["tbl"] != "表1" {
		t.Errorf("table label = %q", labels["tbl"])
	}
}
