package main

// throwaway generator for visual checks; not part of the final app.

import (
	"fmt"
	"os"
	"path/filepath"

	"report-editor/internal/docx"
	"report-editor/internal/html"
	"report-editor/internal/model"
)

func main() {
	doc := &model.Doc{
		Title:    "LTspiceを用いた電気・電子回路のシミュレーション",
		Subtitle: "過渡応答",
		Meta: model.Meta{
			ExperimentDate: "2026年10月9日",
			SubmitDate:     "2026年11月6日",
			Name:           "丸山皓世",
			StudentID:      "2411237",
		},
		Blocks: []model.Block{
			{ID: "b1", Type: model.TypeH1, Content: model.RichText{{Text: "目的"}}},
			{ID: "b2", Type: model.TypeP, Content: model.RichText{{Text: "本実験では、主に交流回路の解析と過渡現象, 電子回路の動作理解のための補助ツールとして LTspice を活用できることを目標とした.。"}}},
			{ID: "b3", Type: model.TypeH1, Content: model.RichText{{Text: "検討課題"}}},
			{ID: "b4", Type: model.TypeList, Content: model.RichText{{Text: "LTspiceのトランジェント解析により RL直列回路の過渡応答を再現した。電流と抵抗の両端電圧、コイルの両端電圧をプロットした。"}}},
			{ID: "b5", Type: model.TypeP, Content: model.RichText{{Text: "コンデンサの電荷は"}}},
			{ID: "b6", Type: model.TypeEquation, Content: model.RichText{{Math: "q(t) = Cv_C(t)"}}},
			{ID: "b7", Type: model.TypeP, Content: model.RichText{{Text: "であるから、"}}},
			{ID: "b8", Type: model.TypeEquation, Content: model.RichText{{Math: "i(t) = \\frac{dq}{dt} = C\\frac{dv_C}{dt}"}}},
			{ID: "b9", Type: model.TypeP, Content: model.RichText{{Text: "キルヒホッフの電圧則より"}}},
			{ID: "b10", Type: model.TypeEquation, Content: model.RichText{{Math: "E = Ri(t) + v_C(t)"}}},
			{ID: "b11", Type: model.TypeP, Content: model.RichText{{Text: "となる。両辺を RC で割り、積分因子 "}, {Math: "e^{t/(RC)}"}, {Text: " を掛けると、"}}},
			{ID: "b12", Type: model.TypeEquation, Content: model.RichText{{Math: "\\frac{d}{dt}\\left[v_C e^{t/(RC)}\\right] = \\frac{E}{RC}e^{t/(RC)}"}}},
			{ID: "b13", Type: model.TypeEquation, Content: model.RichText{{Math: "v_C(t) = E + Ae^{-t/(RC)}"}}},
			{ID: "b14", Type: model.TypeEquation, Content: model.RichText{{Math: "v_C(t) = E\\left(1-e^{-t/(RC)}\\right)"}}},
			{ID: "b15", Type: model.TypeEquation, Content: model.RichText{{Math: "\\tau = RC"}}},
			{ID: "b16", Type: model.TypeEquation, Content: model.RichText{{Math: "v_C = 0.632E,\\ v_R = 0.368E,\\ i = 0.368\\frac{E}{R}"}}},
			{ID: "b17", Type: model.TypeTable, HasHeader: true, Caption: "表1　非安定マルチバイブレータにおける各条件", Rows: [][]model.RichText{
				{{}, {{Text: "Rb[Ω]"}}, {{Text: "Rc[Ω]"}}, {{Text: "C1[μF]"}}, {{Text: "C2[μF]"}}},
				{{{Text: "条件1"}}, {{Text: "100"}}, {{Text: "1k"}}, {{Text: "10"}}, {{Text: "10"}}},
				{{{Text: "条件2"}}, {{Text: "100"}}, {{Text: "1k"}}, {{Text: "10"}}, {{Text: "1"}}},
			}},
		},
	}
	dir := os.Args[1]
	res, err := docx.Export(doc)
	if err != nil {
		panic(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "sample.docx"), res.Data, 0o644); err != nil {
		panic(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "sample.html"), []byte(html.Render(doc, true)), 0o644); err != nil {
		panic(err)
	}
	fmt.Println("written")
}
