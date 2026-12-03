package main

import (
	"os"
	"testing"
)

func TestImportTransient(t *testing.T) {
	data, err := os.ReadFile("/home/paleblue_2032/Documents/LTspiceを用いた電気・電子回路のシミュレーション_過渡応答.docx")
	if err != nil {
		t.Skip("sample not found")
	}
	doc, err := importDocx(data)
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, b := range doc.Blocks {
		counts[b.Type]++
	}
	if doc.Title == "" {
		t.Error("title should be imported")
	}
	if doc.Meta.Name == "" {
		t.Error("meta should be imported")
	}
	if counts["equation"] < 10 {
		t.Errorf("expected equations, got %v", counts)
	}
	if counts["figure"] < 8 {
		t.Errorf("expected figures, got %v", counts)
	}
}

func TestImportAllSamplesHaveFigures(t *testing.T) {
	for _, name := range []string{"基本回路", "電子回路"} {
		data, err := os.ReadFile("/home/paleblue_2032/Documents/LTspiceを用いた電気・電子回路のシミュレーション_" + name + ".docx")
		if err != nil {
			t.Skip("sample not found")
		}
		doc, err := importDocx(data)
		if err != nil {
			t.Fatal(err)
		}
		figs := 0
		for _, b := range doc.Blocks {
			if b.Type == "figure" && b.Image != "" {
				figs++
			}
		}
		if figs == 0 {
			t.Errorf("%s: no figures with images", name)
		}
	}
}

func TestImportTable(t *testing.T) {
	data, err := os.ReadFile("/home/paleblue_2032/Documents/LTspiceを用いた電気・電子回路のシミュレーション_電子回路.docx")
	if err != nil {
		t.Skip("sample not found")
	}
	doc, err := importDocx(data)
	if err != nil {
		t.Fatal(err)
	}
	found := false
	for _, b := range doc.Blocks {
		if b.Type == "table" && len(b.Rows) > 0 {
			found = true
		}
	}
	if !found {
		t.Error("expected a table")
	}
}
