package html

// printCSS reproduces the analysed A4 layout: 30mm top / 30mm sides margins,
// YuMincho-style body at 12pt with 18.4pt leading, 16pt bold headings.
const printCSS = `
@page { size: A4; margin: 35mm 30mm 30mm 30mm; }
* { box-sizing: border-box; }
html, body { margin: 0; padding: 0; }
body {
  font-family: "MS Mincho", "ＭＳ 明朝", "Yu Mincho", "YuMincho", "Noto Serif CJK JP", serif;
  font-size: 12pt;
  line-height: 18pt;
  color: #000;
  -webkit-print-color-adjust: exact;
  print-color-adjust: exact;
}
.page.cover { page-break-after: always; padding-top: 55mm; }
.cover .title {
  font-family: "Yu Gothic", "YuGothic", "游ゴシック", "Noto Sans CJK JP", sans-serif;
  font-weight: 700;
  font-size: 28pt;
  line-height: 1.35;
  text-align: center;
  margin: 0 0 8pt;
}
.cover .subtitle {
  font-family: "Yu Gothic", "YuGothic", "游ゴシック", "Noto Sans CJK JP", sans-serif;
  font-weight: 700;
  font-size: 28pt;
  text-align: center;
  margin: 0;
}
.cover .meta { margin-top: 105mm; padding-left: 55mm; }
.cover .meta-row { font-size: 12pt; line-height: 20.8pt; white-space: nowrap; }
.cover .meta-label { letter-spacing: 0; }

.body { padding: 0; }
h2.h1 {
  font-family: "Yu Gothic", "YuGothic", "游ゴシック", "Noto Sans JP", sans-serif;
  font-weight: 700;
  font-size: 16pt;
  line-height: 21pt;
  margin: 19.3pt 0 7pt;
  page-break-after: avoid;
}
h3.h2 {
  font-family: inherit;
  font-weight: 400;
  font-size: 12pt;
  line-height: 18pt;
  margin: 7pt 0 4pt;
  page-break-after: avoid;
}
p { margin: 2pt 0; text-indent: 1em; }
.list, .bullet {
  display: flex;
  margin: 0;
  padding-left: 3.17mm;
  text-indent: 0;
}
.list .marker, .bullet .marker { flex: 0 0 auto; }
.list .list-body, .bullet .list-body { flex: 1 1 auto; padding-left: 0; }
.bullet { padding-left: 0; }
.equation { margin: 3pt 0 3pt 3.17mm; line-height: 1.15; }
.equation math { font-family: "Cambria Math", "Latin Modern Math", "STIX Two Math", serif; font-size: 12pt; }
.m math { font-size: 12pt; }
figure { margin: 6pt 0 8pt; text-align: center; page-break-inside: avoid; }
figure img { max-width: 100%; height: auto; }
figcaption {
  font-family: "MS Mincho", "ＭＳ 明朝", "Yu Mincho", "Noto Serif CJK JP", serif;
  font-size: 12pt;
  line-height: 18pt;
  margin-top: 2pt;
}
.table-caption { text-align: center; margin: 6pt 0 3pt; }
table.grid {
  border-collapse: collapse;
  margin: 0 auto 8pt;
  font-size: 12pt;
  line-height: 16pt;
}
table.grid td, table.grid th {
  border: 1px solid #000;
  padding: 1pt 4pt;
  text-align: center;
  vertical-align: middle;
}
table.grid th.head { background: #f2f2f2; font-weight: 400; }
.pagebreak { page-break-after: always; }

body.print .page.cover { page-break-after: always; }

/* Screen preview: white A4 sheets scaled by the iframe script. */
body.screen { background: #e9ebef; padding: 14px 0; }
body.screen .page {
  width: 210mm;
  min-height: 297mm;
  background: #fff;
  margin: 0 auto 16px;
  padding: 35mm 30mm 30mm;
  box-shadow: 0 2px 14px rgba(20, 30, 50, .16);
}
body.screen .page.cover { padding-top: 35mm; }
body.screen .cover .meta { margin-top: 88mm; }
`

const screenFitScript = `<script>
(function () {
  function fit() {
    var width = document.documentElement.clientWidth || 800;
    var page = 210 * 96 / 25.4;
    var zoom = Math.min(1, (width - 12) / page);
    document.body.style.zoom = zoom || 1;
  }
  window.addEventListener("resize", fit);
  fit();
})();
</script>`

