package model

import "time"

// NewDocument returns a blank report with the standard chapter skeleton.
func NewDocument() *Doc {
	now := time.Now()
	next := func(d time.Duration) string {
		return now.Add(d).Format("2006年1月2日")
	}
	return &Doc{
		Version: 1,
		Title:   "レポートタイトル",
		Meta: Meta{
			ExperimentDate: next(-7 * 24 * time.Hour),
			SubmitDate:     next(0),
			Name:           "",
			StudentID:      "",
		},
		Blocks: []Block{
			{ID: "h1-purpose", Type: TypeH1, Content: RichText{{Text: "目的"}}},
			{ID: "p-purpose", Type: TypeP},
			{ID: "h1-tasks", Type: TypeH1, Content: RichText{{Text: "検討課題"}}},
			{ID: "list-1", Type: TypeList},
			{ID: "h1-refs", Type: TypeH1, Content: RichText{{Text: "参考文献"}}},
			{ID: "p-ref-1", Type: TypeP},
		},
	}
}

// NewBlock creates a block with a unique id.
func NewBlock(kind string) Block {
	return Block{ID: newID(), Type: kind, AutoNumber: boolPtr(true)}
}

func boolPtr(b bool) *bool { return &b }

func newID() string {
	const alphabet = "abcdefghijklmnopqrstuvwxyz0123456789"
	b := make([]byte, 10)
	n := time.Now().UnixNano()
	for i := range b {
		b[i] = alphabet[int(n%int64(len(alphabet)))]
		n /= 7
	}
	b[0] = 'b'
	return string(b)
}
