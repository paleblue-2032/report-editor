package mathx

import (
	"strings"
	"testing"
)

func TestMathMLFraction(t *testing.T) {
	out := MathML(Parse(`\frac{E}{R}`))
	if !strings.Contains(out, "<mfrac>") {
		t.Fatalf("expected mfrac, got %s", out)
	}
	if !strings.Contains(out, "<mi>E</mi>") || !strings.Contains(out, "<mi>R</mi>") {
		t.Fatalf("expected numerator/denominator, got %s", out)
	}
}

func TestMathMLScripts(t *testing.T) {
	out := MathML(Parse(`e^{-t/(RC)}`))
	if !strings.Contains(out, "<msup>") {
		t.Fatalf("expected msup, got %s", out)
	}
	out = MathML(Parse(`x_{i}^{2}`))
	if !strings.Contains(out, "<msubsup>") {
		t.Fatalf("expected msubsup, got %s", out)
	}
}

func TestMathMLNary(t *testing.T) {
	out := MathML(Parse(`\sum_{i=0}^{n} x_i`))
	if !strings.Contains(out, "munderover") && !strings.Contains(out, "msubsup") {
		t.Fatalf("expected limits, got %s", out)
	}
}

func TestMathMLDelim(t *testing.T) {
	out := MathML(Parse(`\left(1 - e^{-t}\right)`))
	if !strings.Contains(out, `fence="true"`) {
		t.Fatalf("expected fences, got %s", out)
	}
}

func TestOMMLFraction(t *testing.T) {
	out := OMML(Parse(`\frac{dq}{dt}`))
	if !strings.Contains(out, "<m:f>") || !strings.Contains(out, "<m:num>") {
		t.Fatalf("expected fraction, got %s", out)
	}
}

func TestOMMLBracketsAndSup(t *testing.T) {
	out := OMML(Parse(`v_C(t) = E\left(1 - e^{-t/(RC)}\right)`))
	if !strings.Contains(out, "<m:d>") {
		t.Fatalf("expected delimiter, got %s", out)
	}
	if !strings.Contains(out, "<m:sSup>") {
		t.Fatalf("expected superscript, got %s", out)
	}
}

func TestOMMLNary(t *testing.T) {
	out := OMML(Parse(`\int_{0}^{1} f dt`))
	if !strings.Contains(out, "<m:nary>") {
		t.Fatalf("expected nary, got %s", out)
	}
}
