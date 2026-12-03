"use strict";

const state = {
  doc: null,
  path: null,
  selected: null,
  labels: {},
  mathTarget: null,   // {blockId, runIndex}
  figureTarget: null,
  tableTarget: null,
  saveTimer: null,
  lastSavedDoc: "",
};

const $ = (sel) => document.querySelector(sel);
const api = {
  async get(url) {
    const res = await fetch(url);
    if (!res.ok) throw new Error(await res.text());
    return res.json();
  },
  async post(url, body) {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      let msg = await res.text();
      try { msg = JSON.parse(msg).error || msg; } catch (_) {}
      throw new Error(msg);
    }
    return res.json();
  },
};

function toast(msg, isError) {
  const el = $("#toast");
  el.textContent = msg;
  el.classList.toggle("error", !!isError);
  el.classList.remove("hidden");
  clearTimeout(el._t);
  el._t = setTimeout(() => el.classList.add("hidden"), isError ? 6000 : 2600);
}

function uid() {
  return "b" + Math.random().toString(36).slice(2, 10);
}

function richTextToPlain(rt) {
  return (rt || []).map((r) => (r.math ? "$" + r.math + "$" : r.text || "")).join("");
}

function blockContentText(b) {
  return richTextToPlain(b.content || []);
}

async function load() {
  const data = await api.get("/api/doc");
  state.doc = data.doc;
  state.path = data.path || null;
  state.lastSavedDoc = JSON.stringify(state.doc);
  renderAll();
}

function markDirty() {
  state.dirty = true;
  const dirty = JSON.stringify(state.doc) !== state.lastSavedDoc;
  $("#docname").textContent = (state.doc.title || "無題のレポート") + (dirty ? " •" : "");
  clearTimeout(state.saveTimer);
  state.saveTimer = setTimeout(() => {
    localStorage.setItem("report-editor-draft", JSON.stringify(state.doc));
  }, 400);
}

function renderAll() {
  renderMeta();
  renderBlocks();
  renderOutline();
  renderPreview();
  const dirty = JSON.stringify(state.doc) !== state.lastSavedDoc;
  $("#docname").textContent = (state.doc.title || "無題のレポート") + (dirty ? " •" : "");
}

function renderMeta() {
  $("#title-input").value = state.doc.title || "";
  $("#subtitle-input").value = state.doc.subtitle || "";
  const meta = state.doc.meta || {};
  const rows = [
    ["実験日", "experimentDate"],
    ["提出日", "submitDate"],
    ["氏名", "name"],
    ["学籍番号", "studentId"],
  ];
  const wrap = $("#cover-meta");
  wrap.innerHTML = "";
  for (const [label, key] of rows) {
    const row = document.createElement("div");
    row.className = "meta-row";
    row.innerHTML = `<span class="label">${label}</span>`;
    const input = document.createElement("input");
    input.value = meta[key] || "";
    input.addEventListener("input", () => {
      state.doc.meta[key] = input.value;
      markDirty();
      renderPreview();
      renderMetaForm();
    });
    row.appendChild(input);
    wrap.appendChild(row);
  }
  renderMetaForm();
}

function renderMetaForm() {
  const form = $("#metaform");
  const meta = state.doc.meta || {};
  const defs = [
    ["実験日", "experimentDate"],
    ["提出日", "submitDate"],
    ["氏名", "name"],
    ["学籍番号", "studentId"],
  ];
  form.innerHTML = "";
  for (const [label, key] of defs) {
    const field = document.createElement("div");
    field.className = "field";
    field.innerHTML = `<label>${label}</label>`;
    const input = document.createElement("input");
    input.value = meta[key] || "";
    input.addEventListener("input", () => {
      state.doc.meta[key] = input.value;
      markDirty();
      $("#cover-meta").querySelectorAll(".meta-row").forEach((row) => {
        if (row.querySelector(".label").textContent === label) {
          row.querySelector("input").value = input.value;
        }
      });
      renderPreview();
    });
    field.appendChild(input);
    form.appendChild(field);
  }
}

// ---- block editors ---------------------------------------------------------

function kindLabel(kind) {
  return {
    h1: "章", h2: "小章", p: "本文", list: "番号付き", bullet: "箇条書き",
    equation: "数式", figure: "図", table: "表", pagebreak: "改ページ",
  }[kind] || kind;
}

function renderBlocks() {
  const wrap = $("#blocks");
  wrap.innerHTML = "";
  state.doc.blocks.forEach((block, index) => {
    wrap.appendChild(renderBlock(block, index));
  });
}

function labelFor(block) {
  return state.labels[block.id] || "";
}

function renderBlock(block, index) {
  const el = document.createElement("div");
  el.className = "block " + block.type;
  el.dataset.id = block.id;
  if (state.selected === block.id) el.classList.add("selected");

  const handle = document.createElement("div");
  handle.className = "handle";
  const up = document.createElement("button");
  up.textContent = "↑";
  up.title = "上へ";
  up.onclick = (e) => { e.stopPropagation(); moveBlock(index, -1); };
  const down = document.createElement("button");
  down.textContent = "↓";
  down.title = "下へ";
  down.onclick = (e) => { e.stopPropagation(); moveBlock(index, 1); };
  const del = document.createElement("button");
  del.textContent = "✕";
  del.title = "削除";
  del.onclick = (e) => { e.stopPropagation(); deleteBlock(index); };
  handle.append(up, down, del);
  el.appendChild(handle);

  el.addEventListener("click", () => selectBlock(block.id));

  const head = document.createElement("div");
  head.className = "block-head";
  const kind = document.createElement("span");
  kind.className = "block-kind";
  kind.textContent = kindLabel(block.type);
  head.appendChild(kind);
  const num = labelFor(block);
  if (num) {
    const numEl = document.createElement("span");
    numEl.className = "block-num";
    numEl.textContent = num;
    head.appendChild(numEl);
  }
  el.appendChild(head);

  switch (block.type) {
    case "h1":
    case "h2":
    case "list":
    case "bullet":
    case "p":
      el.appendChild(richEditor(block));
      break;
    case "equation":
      el.appendChild(equationBlock(block));
      break;
    case "figure":
      el.appendChild(figureBlock(block));
      break;
    case "table":
      el.appendChild(tableBlock(block));
      break;
    case "pagebreak":
      el.insertAdjacentHTML("beforeend", `<div class="block-kind">―― 改ページ ――</div>`);
      break;
  }
  return el;
}

function selectBlock(id) {
  state.selected = id;
  document.querySelectorAll(".block.selected").forEach((b) => b.classList.remove("selected"));
  const el = document.querySelector(`.block[data-id="${id}"]`);
  if (el) el.classList.add("selected");
}

// Rich text editor. Math is stored as chips and edited in a popover.
function richEditor(block) {
  const editor = document.createElement("div");
  editor.className = "editor-rich";
  editor.contentEditable = "true";
  editor.spellcheck = false;
  editor.dataset.role = "rich";
  editor._block = block;
  fillEditor(editor, block);

  editor.addEventListener("input", () => {
    block.content = readEditor(editor);
    markDirty();
  });
  editor.addEventListener("keydown", (e) => {
    if (e.key === "$" && !e.isComposing) {
      // Convert "$...$" on the line into a math chip.
      if (tryConvertInlineMath(editor, block)) {
        e.preventDefault();
      }
    }
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      splitBlockAtCaret(block);
    }
  });
  editor.addEventListener("paste", (e) => {
    const items = e.clipboardData && e.clipboardData.items;
    if (items) {
      for (const item of items) {
        if (item.type && item.type.startsWith("image/")) {
          e.preventDefault();
          const file = item.getAsFile();
          if (file) insertImageBlock(file);
          return;
        }
      }
    }
    e.preventDefault();
    const text = e.clipboardData.getData("text/plain");
    document.execCommand("insertText", false, text);
  });
  return editor;
}

function fillEditor(editor, block) {
  editor.innerHTML = "";
  editor._block = block;
  const runs = block.content || [];
  runs.forEach((run, i) => {
    if (run.math) {
      const chip = document.createElement("span");
      chip.className = "chip-math";
      chip.dataset.run = String(i);
      chip.title = run.math;
      renderMathInto(chip, run.math, false);
      chip.addEventListener("click", (e) => {
        e.preventDefault();
        e.stopPropagation();
        openMathPopover(block, i, chip);
      });
      chip.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        chip.remove();
        block.content = readEditor(editor);
        markDirty();
        renderPreview();
      });
      editor.appendChild(chip);
    } else {
      const span = document.createElement("span");
      span.textContent = run.text || "";
      if (run.bold) span.style.fontWeight = "700";
      if (run.italic) span.style.fontStyle = "italic";
      if (run.sub) span.style.verticalAlign = "sub";
      if (run.sup) span.style.verticalAlign = "super";
      editor.appendChild(span);
    }
  });
}

function readEditor(editor) {
  const runs = [];
  editor.childNodes.forEach((node) => {
    if (node.nodeType === Node.TEXT_NODE) {
      if (node.textContent) runs.push({ text: node.textContent });
      return;
    }
    if (node.classList && node.classList.contains("chip-math")) {
      runs.push({ math: node.title || node.dataset.tex || "" });
      return;
    }
    const text = node.textContent || "";
    if (!text) return;
    const run = { text };
    const style = node.style || {};
    const tag = (node.tagName || "").toLowerCase();
    if (style.fontWeight === "700" || tag === "b" || tag === "strong") run.bold = true;
    if (style.fontStyle === "italic" || tag === "i" || tag === "em") run.italic = true;
    if (style.verticalAlign === "sub" || tag === "sub") run.sub = true;
    if (style.verticalAlign === "super" || tag === "sup") run.sup = true;
    runs.push(run);
  });
  return runs;
}

function prettyMath(tex) {
  return tex
    .replace(/\\frac\{([^}]*)\}\{([^}]*)\}/g, "($1)/($2)")
    .replace(/\\sqrt\{([^}]*)\}/g, "√($1)")
    .replace(/\^\{([^}]*)\}/g, "^$1")
    .replace(/_\{([^}]*)\}/g, "_$1")
    .replace(/\\[a-zA-Z]+/g, (m) => ({ "\\tau": "τ", "\\pi": "π", "\\alpha": "α", "\\beta": "β", "\\theta": "θ", "\\omega": "ω", "\\infty": "∞", "\\cdot": "⋅", "\\times": "×" }[m] || m.slice(1)))
    .replace(/[{}]/g, "");
}

function tryConvertInlineMath(editor, block) {
  const sel = window.getSelection();
  if (!sel.rangeCount) return false;
  const node = sel.anchorNode;
  if (!node || node.nodeType !== Node.TEXT_NODE) return false;
  const text = node.textContent;
  const caret = sel.anchorOffset;
  const before = text.slice(0, caret);
  const open = before.lastIndexOf("$");
  if (open < 0) return false;
  const inner = before.slice(open + 1);
  if (!inner || inner.includes("$")) return false;
  const start = open;
  const end = caret;
  const range = document.createRange();
  range.setStart(node, start);
  range.setEnd(node, end);
  range.deleteContents();

  const chip = document.createElement("span");
  chip.className = "chip-math";
  chip.title = inner;
  renderMathInto(chip, inner, false);
  block.content = readEditorRaw(editor, { [chip]: inner });
  chip.addEventListener("click", (e) => {
    e.preventDefault();
    openMathPopover(block, -1, chip);
  });
  range.insertNode(chip);
  const after = document.createRange();
  after.setStartAfter(chip);
  after.collapse(true);
  sel.removeAllRanges();
  sel.addRange(after);
  block.content = readEditor(editor);
  markDirty();
  return true;
}

function readEditorRaw(editor, extra) {
  const runs = [];
  editor.childNodes.forEach((node) => {
    if (node.nodeType === Node.TEXT_NODE) {
      if (node.textContent) runs.push({ text: node.textContent });
      return;
    }
    if (node.classList && node.classList.contains("chip-math")) {
      if (extra && extra[node]) {
        runs.push({ math: extra[node] });
      } else if (node.title) {
        runs.push({ math: node.title });
      }
      return;
    }
    if (node.textContent) runs.push({ text: node.textContent });
  });
  return runs;
}

function equationBlock(block) {
  const el = document.createElement("div");
  el.className = "math-block";
  el.title = "クリックで編集";
  const tex = block.content && block.content[0] ? block.content[0].math || "" : "";
  renderMathInto(el, tex, true);
  el.addEventListener("click", () => {
    openMathPopover(block, 0, el, true);
  });
  return el;
}

// renderMathInto replaces an element with typeset math (MathML) and keeps the
// TeX source available for editing.
function renderMathInto(el, tex, display) {
  if (!tex) {
    el.innerHTML = '<span class="math-hint">クリックして数式を入力</span>';
    return;
  }
  el.dataset.tex = tex;
  api.post("/api/math", { tex, display: !!display })
    .then((res) => {
      if (el.dataset.tex === tex) el.innerHTML = res.mathml;
    })
    .catch(() => {
      el.textContent = tex;
    });
}

function figureBlock(block) {
  const wrap = document.createElement("div");
  const preview = document.createElement("div");
  preview.className = "figure-preview";
  if (block.image) {
    const img = document.createElement("img");
    img.src = block.image;
    img.style.width = (block.widthCm || 15) + "cm";
    img.style.maxWidth = "100%";
    preview.appendChild(img);
  } else {
    preview.innerHTML = `<div class="figure-meta">画像が未設定です（クリックで選択）</div>`;
  }
  preview.style.cursor = "pointer";
  preview.addEventListener("click", () => openFigurePopover(block));
  wrap.appendChild(preview);

  const meta = document.createElement("div");
  meta.className = "figure-meta";
  const label = document.createElement("span");
  label.textContent = (block.caption || labelFor(block)) || "";
  meta.appendChild(label);
  // Inline width slider: drag to resize the figure without opening a dialog.
  const range = document.createElement("input");
  range.type = "range";
  range.min = "2";
  range.max = "17";
  range.step = "0.1";
  range.value = String(block.widthCm || 15);
  const val = document.createElement("span");
  val.textContent = Number(block.widthCm || 15).toFixed(1) + "cm";
  range.addEventListener("input", () => {
    block.widthCm = Number(range.value);
    val.textContent = Number(range.value).toFixed(1) + "cm";
    const img = preview.querySelector("img");
    if (img) img.style.width = range.value + "cm";
    markDirty();
    renderPreview();
  });
  range.addEventListener("click", (e) => e.stopPropagation());
  meta.append(range, val);
  wrap.appendChild(meta);
  return wrap;
}

function tableBlock(block) {
  const wrap = document.createElement("div");
  wrap.className = "table-wrap";
  const table = document.createElement("table");
  (block.rows || []).forEach((row, ri) => {
    const tr = document.createElement("tr");
    row.forEach((cell, ci) => {
      const td = document.createElement(block.hasHeader && ri === 0 ? "th" : "td");
      const input = document.createElement("input");
      input.value = richTextToPlain(cell);
      input.addEventListener("input", () => {
        block.rows[ri][ci] = input.value ? [{ text: input.value }] : [];
        markDirty();
        renderPreview();
      });
      td.appendChild(input);
      tr.appendChild(td);
    });
    table.appendChild(tr);
  });
  wrap.appendChild(table);
  const bar = document.createElement("div");
  bar.className = "figure-meta";
  const cap = document.createElement("span");
  cap.textContent = block.caption || labelFor(block);
  const edit = document.createElement("button");
  edit.textContent = "編集";
  edit.onclick = () => openTablePopover(block);
  bar.append(cap, edit);
  wrap.appendChild(bar);
  return wrap;
}

// ---- outline ---------------------------------------------------------------

function renderOutline() {
  const outline = $("#outline");
  outline.innerHTML = "";
  for (const block of state.doc.blocks) {
    if (!["h1", "h2", "figure", "table"].includes(block.type)) continue;
    const item = document.createElement("div");
    item.className = "outline-item";
    if (block.type === "h2") item.classList.add("h2");
    if (block.type === "figure") item.classList.add("fig");
    if (block.type === "table") item.classList.add("tbl");
    let label = "";
    if (block.type === "h1" || block.type === "h2") label = labelFor(block);
    let text = blockContentText(block);
    if (block.type === "figure") text = block.caption || labelFor(block);
    if (block.type === "table") text = block.caption || labelFor(block);
    item.innerHTML = label ? `<span class="outline-num">${escapeHtml(label)}</span>${escapeHtml(text)}` : escapeHtml(text);
    item.onclick = () => {
      selectBlock(block.id);
      const el = document.querySelector(`.block[data-id="${block.id}"]`);
      if (el) el.scrollIntoView({ behavior: "smooth", block: "center" });
    };
    outline.appendChild(item);
  }
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}

// ---- preview ---------------------------------------------------------------

let previewTimer = null;
function renderPreview() {
  clearTimeout(previewTimer);
  previewTimer = setTimeout(async () => {
    try {
      const res = await fetch("/api/preview", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(state.doc),
      });
      const html = await res.text();
      $("#preview").srcdoc = html;
    } catch (e) {
      // preview failures should not interrupt editing
    }
  }, 220);
}

// ---- block operations ------------------------------------------------------

function moveBlock(index, delta) {
  const target = index + delta;
  if (target < 0 || target >= state.doc.blocks.length) return;
  const [block] = state.doc.blocks.splice(index, 1);
  state.doc.blocks.splice(target, 0, block);
  markDirty();
  refreshLabels().then(renderAll);
}

function deleteBlock(index) {
  state.doc.blocks.splice(index, 1);
  markDirty();
  refreshLabels().then(renderAll);
}

function splitBlockAtCaret(block) {
  const index = state.doc.blocks.findIndex((b) => b.id === block.id);
  if (index < 0) return;
  const next = { id: uid(), type: "p", content: [] };
  state.doc.blocks.splice(index + 1, 0, next);
  markDirty();
  refreshLabels().then(renderAll);
}

async function addBlock(kind) {
  const block = { id: uid(), type: kind };
  if (kind === "list") block.autoNumber = true;
  if (kind === "figure") block.widthCm = 15;
  if (kind === "table") {
    block.rows = [[[], []], [[], []]];
    block.hasHeader = true;
  }
  // Insert after the selected block, or append.
  const selIdx = state.doc.blocks.findIndex((b) => b.id === state.selected);
  if (selIdx >= 0) state.doc.blocks.splice(selIdx + 1, 0, block);
  else state.doc.blocks.push(block);
  state.selected = block.id;
  markDirty();
  await refreshLabels();
  renderAll();
  if (kind === "figure") openFigurePopover(block);
  if (kind === "table") openTablePopover(block);
  if (kind === "equation") {
    const el = document.querySelector(`.block[data-id="${block.id}"] .math-block`);
    if (el) openMathPopover(block, 0, el, true);
  }
  const el = document.querySelector(`.block[data-id="${block.id}"]`);
  if (el) el.scrollIntoView({ behavior: "smooth", block: "center" });
}

function relabel() {
  // Ask the Go side for labels so preview/outline numbering always matches the
  // docx writer. The endpoint is cheap and keeps one source of truth.
  return api.post("/api/labels", state.doc).then((res) => {
    state.labels = res.labels || {};
  });
}

async function refreshLabels() {
  try {
    await relabel();
  } catch (_) {
    // The server may not expose the endpoint in dev; derive locally.
    state.labels = deriveLabels(state.doc);
  }
}

function deriveLabels(doc) {
  const out = {};
  let h1 = 0, h2 = 0, li = 0, fig = 0, tbl = 0;
  for (const b of doc.blocks) {
    if (b.type === "h1") { h1++; h2 = 0; li = 0; out[b.id] = h1 + "."; }
    else if (b.type === "h2") { h2++; out[b.id] = h1 + "." + h2; }
    else if (b.type === "list") {
      if (b.autoNumber === false) out[b.id] = b.marker || "";
      else { li++; out[b.id] = "（" + li + "）"; }
    } else if (b.type === "bullet") out[b.id] = "・";
    else if (b.type === "figure") { fig++; out[b.id] = b.label || ("図" + fig); }
    else if (b.type === "table") { tbl++; out[b.id] = b.label || ("表" + tbl); }
  }
  return out;
}

// ---- math popover ----------------------------------------------------------

const MATH_PALETTE = [
  ["\\frac{a}{b}", "a/b"],
  ["\\sqrt{x}", "√"],
  ["\\sqrt[n]{x}", "ⁿ√"],
  ["x^{2}", "x²"],
  ["x_{i}", "xᵢ"],
  ["x_{i}^{2}", "xᵢ²"],
  ["\\sum_{i=0}^{n}", "∑"],
  ["\\int_{a}^{b}", "∫"],
  ["\\lim_{x \\to 0}", "lim"],
  ["\\left( x \\right)", "( )"],
  ["\\alpha", "α"], ["\\beta", "β"], ["\\gamma", "γ"], ["\\theta", "θ"],
  ["\\lambda", "λ"], ["\\mu", "μ"], ["\\pi", "π"], ["\\sigma", "σ"],
  ["\\tau", "τ"], ["\\phi", "φ"], ["\\omega", "ω"], ["\\Omega", "Ω"],
  ["\\Delta", "Δ"], ["\\infty", "∞"], ["\\cdot", "⋅"], ["\\times", "×"],
  ["\\pm", "±"], ["\\le", "≤"], ["\\ge", "≥"], ["\\ne", "≠"],
  ["\\approx", "≈"], ["\\to", "→"], ["\\partial", "∂"],
];

let mathTargetEl = null;
let mathIsNewChip = false;

function openMathPopover(block, runIndex, anchorEl, isBlock) {
  state.mathTarget = { block, runIndex, isBlock };
  mathTargetEl = anchorEl;
  const pop = $("#math-popover");
  const src = $("#math-src");
  let tex = "";
  if (isBlock) {
    tex = block.content && block.content[0] ? block.content[0].math || "" : "";
  } else if (block && block.content && block.content[runIndex]) {
    tex = block.content[runIndex].math || "";
  } else {
    tex = anchorEl.title || "";
  }
  src.value = tex;
  renderMathLive();
  positionPopover(pop, anchorEl);
  pop.classList.remove("hidden");
  src.focus();
  src.select();
}

function renderMathLive() {
  const tex = $("#math-src").value;
  api.post("/api/math", { tex, display: true })
    .then((res) => {
      $("#math-live").innerHTML = res.mathml;
    })
    .catch(() => {
      $("#math-live").textContent = tex;
    });
}

function applyMath() {
  const tex = $("#math-src").value.trim();
  const target = state.mathTarget;
  if (!target) return;
  const { block, runIndex, isBlock } = target;
  if (isBlock) {
    block.content = tex ? [{ math: tex }] : [];
    markDirty();
    refreshLabels().then(() => {
      const el = document.querySelector(`.block[data-id="${block.id}"] .math-block`);
      if (el) renderMathInto(el, tex, true);
      renderOutline();
      renderPreview();
    });
    $("#math-popover").classList.add("hidden");
    return;
  }
  const chip = mathTargetEl;
  if (chip && chip.classList && chip.classList.contains("chip-math")) {
    if (!tex) {
      chip.remove();
    } else {
      chip.title = tex;
      chip.title = tex;
      renderMathInto(chip, tex, false);
    }
    const editor = chip.closest(".editor-rich");
    if (editor) {
      block.content = readEditor(editor);
      markDirty();
      renderPreview();
    }
  } else if (mathIsNewChip) {
    // applying to a newly inserted chip: nothing else to do
  }
  $("#math-popover").classList.add("hidden");
}

function positionPopover(pop, anchor) {
  const rect = anchor.getBoundingClientRect();
  let left = rect.left;
  let top = rect.bottom + 8;
  left = Math.min(left, window.innerWidth - 400);
  left = Math.max(8, left);
  if (top + 320 > window.innerHeight) top = Math.max(8, rect.top - 330);
  pop.style.left = left + "px";
  pop.style.top = top + "px";
}

// ---- figure popover --------------------------------------------------------

function openFigurePopover(block) {
  state.figureTarget = block;
  $("#fig-width").value = block.widthCm || 15;
  $("#fig-width-val").textContent = Number(block.widthCm || 15).toFixed(1);
  $("#fig-caption").value = block.caption || "";
  $("#fig-label").value = block.label || "";
  const anchor = document.querySelector(`.block[data-id="${block.id}"]`);
  positionPopover($("#figure-popover"), anchor || document.body);
  $("#figure-popover").classList.remove("hidden");
}

function applyFigure() {
  const block = state.figureTarget;
  if (!block) return;
  block.widthCm = Number($("#fig-width").value);
  block.caption = $("#fig-caption").value;
  block.label = $("#fig-label").value.trim();
  markDirty();
  refreshLabels().then(renderAll);
  $("#figure-popover").classList.add("hidden");
}

// ---- table popover ---------------------------------------------------------

let tableDraft = null;
function openTablePopover(block) {
  state.tableTarget = block;
  tableDraft = {
    rows: (block.rows || []).map((row) => row.map((cell) => richTextToPlain(cell))),
    hasHeader: block.hasHeader !== false,
    caption: block.caption || "",
  };
  if (tableDraft.rows.length === 0) tableDraft.rows = [["", ""], ["", ""]];
  $("#tbl-rows").value = tableDraft.rows.length;
  $("#tbl-cols").value = tableDraft.rows[0].length;
  $("#tbl-header").checked = tableDraft.hasHeader;
  $("#tbl-caption").value = tableDraft.caption;
  renderTableGrid();
  const anchor = document.querySelector(`.block[data-id="${block.id}"]`);
  positionPopover($("#table-popover"), anchor || document.body);
  $("#table-popover").classList.remove("hidden");
}

function renderTableGrid() {
  const grid = $("#tbl-grid");
  grid.style.gridTemplateColumns = `repeat(${tableDraft.rows[0].length}, minmax(0, 1fr))`;
  grid.innerHTML = "";
  tableDraft.rows.forEach((row, ri) => {
    row.forEach((cell, ci) => {
      const input = document.createElement("input");
      input.value = cell;
      input.placeholder = ri === 0 && tableDraft.hasHeader ? "ヘッダー" : "";
      input.addEventListener("input", () => {
        tableDraft.rows[ri][ci] = input.value;
      });
      grid.appendChild(input);
    });
  });
}

function resizeTable() {
  const rows = Math.max(1, Number($("#tbl-rows").value) || 1);
  const cols = Math.max(1, Number($("#tbl-cols").value) || 1);
  const next = [];
  for (let r = 0; r < rows; r++) {
    next.push([]);
    for (let c = 0; c < cols; c++) {
      next[r][c] = tableDraft.rows[r] && tableDraft.rows[r][c] !== undefined ? tableDraft.rows[r][c] : "";
    }
  }
  tableDraft.rows = next;
  renderTableGrid();
}

function applyTable() {
  const block = state.tableTarget;
  if (!block) return;
  block.hasHeader = $("#tbl-header").checked;
  block.caption = $("#tbl-caption").value;
  block.rows = tableDraft.rows.map((row) =>
    row.map((cell) => (cell ? [{ text: cell }] : []))
  );
  markDirty();
  refreshLabels().then(renderAll);
  $("#table-popover").classList.add("hidden");
}

// ---- file operations -------------------------------------------------------

async function saveDoc(asNew) {
  let path = state.path;
  if (!path || asNew) {
    try {
      const res = await api.post("/api/dialog/save", { kind: "report", suggested: "report.report.json" });
      path = res.path;
    } catch (e) {
      toast("保存先を選択できませんでした: " + e.message, true);
      return;
    }
  }
  try {
    await api.post("/api/save", { path, doc: state.doc });
    state.path = path;
    state.lastSavedDoc = JSON.stringify(state.doc);
    $("#docname").textContent = state.doc.title || "無題のレポート";
    toast("保存しました: " + path);
  } catch (e) {
    toast("保存に失敗しました: " + e.message, true);
  }
}

async function openDoc() {
  try {
    const res = await api.post("/api/dialog/open", { kind: "report" });
    const opened = await api.post("/api/open", { path: res.path });
    state.doc = opened.doc;
    state.path = opened.path;
    state.lastSavedDoc = JSON.stringify(state.doc);
    renderAll();
    refreshLabels().then(renderAll);
    toast("開きました: " + res.path);
  } catch (e) {
    toast("開けませんでした: " + e.message, true);
  }
}

async function insertImageBlock(file) {
  const form = new FormData();
  form.append("image", file);
  try {
    const res = await fetch("/api/image", { method: "POST", body: form });
    const data = await res.json();
    const block = { id: uid(), type: "figure", image: data.dataUrl, widthCm: 15, caption: "" };
    const selIdx = state.doc.blocks.findIndex((b) => b.id === state.selected);
    if (selIdx >= 0) state.doc.blocks.splice(selIdx + 1, 0, block);
    else state.doc.blocks.push(block);
    state.selected = block.id;
    markDirty();
    await refreshLabels();
    renderAll();
    openFigurePopover(block);
  } catch (err) {
    toast("画像を取り込めませんでした", true);
  }
}

async function importDocxFile(file) {
  const form = new FormData();
  form.append("docx", file);
  const res = await fetch("/api/import/docx", { method: "POST", body: form });
  if (!res.ok) throw new Error(await res.text());
  const data = await res.json();
  state.doc = data.doc;
  state.path = null;
  state.lastSavedDoc = "";
  renderAll();
  await refreshLabels();
  renderAll();
}

async function exportDocx() {
  try {
    const res = await api.post("/api/dialog/save", { kind: "docx", suggested: (state.doc.title || "report") + ".docx" });
    const saved = await api.post("/api/export/docx", { doc: state.doc, path: res.path });
    toast("docx を書き出しました: " + saved.path);
  } catch (e) {
    toast("docx 書き出し失敗: " + e.message, true);
  }
}

async function exportPDF() {
  const status = $("#status");
  status.textContent = "PDF 生成中…";
  try {
    const res = await api.post("/api/dialog/save", { kind: "pdf", suggested: (state.doc.title || "report") + ".pdf" });
    const saved = await api.post("/api/export/pdf", { doc: state.doc, path: res.path });
    toast("PDF を書き出しました: " + saved.path + " (" + saved.browser + ")");
  } catch (e) {
    toast("PDF 書き出し失敗: " + e.message, true);
  } finally {
    status.textContent = "";
  }
}

async function newDoc() {
  state.doc = {
    version: 1,
    title: "レポートタイトル",
    meta: { experimentDate: "", submitDate: "", name: "", studentId: "" },
    blocks: [
      { id: uid(), type: "h1", content: [{ text: "目的" }] },
      { id: uid(), type: "p", content: [] },
      { id: uid(), type: "h1", content: [{ text: "検討課題" }] },
      { id: uid(), type: "list", autoNumber: true, content: [] },
      { id: uid(), type: "h1", content: [{ text: "参考文献" }] },
      { id: uid(), type: "p", content: [] },
    ],
  };
  state.path = null;
  state.selected = null;
  await refreshLabels();
  renderAll();
}

// ---- wiring ----------------------------------------------------------------

function activeRichEditor() {
  const sel = window.getSelection();
  if (!sel || !sel.rangeCount) return null;
  let node = sel.anchorNode;
  while (node && node !== document.body) {
    if (node.classList && node.classList.contains("editor-rich")) return node;
    node = node.parentNode;
  }
  return null;
}

function applyFormat(kind) {
  const editor = activeRichEditor();
  if (!editor) {
    toast("本文を選択してから使ってください", true);
    return;
  }
  editor.focus();
  if (kind === "bold") document.execCommand("bold");
  else if (kind === "italic") document.execCommand("italic");
  else if (kind === "sub") document.execCommand("subscript");
  else if (kind === "sup") document.execCommand("superscript");
  else if (kind === "clear") {
    document.execCommand("removeFormat");
    document.execCommand("subscript", false, null);
    document.execCommand("superscript", false, null);
  } else if (kind === "math") {
    const sel = window.getSelection();
    const text = sel.toString();
    if (!text) {
      toast("数式にしたい文字を選択してください", true);
      return;
    }
    const range = sel.getRangeAt(0);
    const chip = document.createElement("span");
    chip.className = "chip-math";
    chip.title = text;
    renderMathInto(chip, text, false);
    range.deleteContents();
    range.insertNode(chip);
    const after = document.createRange();
    after.setStartAfter(chip);
    after.collapse(true);
    sel.removeAllRanges();
    sel.addRange(after);
  }
  const block = editor._block;
  if (block) {
    block.content = readEditor(editor);
    markDirty();
    renderPreview();
  }
}

function bind() {
  $("#title-input").addEventListener("input", (e) => {
    state.doc.title = e.target.value;
    markDirty();
    renderPreview();
  });
  $("#subtitle-input").addEventListener("input", (e) => {
    state.doc.subtitle = e.target.value;
    markDirty();
    renderPreview();
  });
  document.querySelectorAll("#addbar button").forEach((btn) => {
    btn.onclick = () => addBlock(btn.dataset.add);
  });
  document.querySelectorAll("#formatbar button").forEach((btn) => {
    btn.onmousedown = (e) => e.preventDefault(); // keep the selection
    btn.onclick = () => applyFormat(btn.dataset.fmt);
  });
  $("#btn-new").onclick = newDoc;
  $("#btn-open").onclick = openDoc;
  $("#btn-save").onclick = () => saveDoc(false);
  $("#btn-docx").onclick = exportDocx;
  $("#btn-pdf").onclick = exportPDF;

  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      saveDoc(false);
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") {
      if (activeRichEditor()) { e.preventDefault(); applyFormat("bold"); }
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "i") {
      if (activeRichEditor()) { e.preventDefault(); applyFormat("italic"); }
    }
  });

  // math popover
  const palette = $("#math-palette");
  for (const [tex, label] of MATH_PALETTE) {
    const btn = document.createElement("button");
    btn.textContent = label;
    btn.title = tex;
    btn.onclick = () => {
      const ta = $("#math-src");
      const start = ta.selectionStart;
      const value = ta.value;
      ta.value = value.slice(0, start) + tex + value.slice(ta.selectionEnd);
      ta.focus();
      const caret = start + tex.length;
      ta.setSelectionRange(caret, caret);
      renderMathLive();
    };
    palette.appendChild(btn);
  }
  $("#math-src").addEventListener("input", renderMathLive);
  $("#math-src").addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      applyMath();
    }
    if (e.key === "Escape") $("#math-popover").classList.add("hidden");
  });
  $("#math-apply").onclick = applyMath;
  $("#math-cancel").onclick = () => $("#math-popover").classList.add("hidden");

  // figure popover
  $("#fig-file").addEventListener("change", async (e) => {
    const file = e.target.files[0];
    if (!file) return;
    const form = new FormData();
    form.append("image", file);
    try {
      const res = await fetch("/api/image", { method: "POST", body: form });
      const data = await res.json();
      if (state.figureTarget) {
        state.figureTarget.image = data.dataUrl;
        state.figureTarget.imageName = data.name;
        markDirty();
        refreshLabels().then(renderAll);
      }
    } catch (err) {
      toast("画像を読み込めませんでした", true);
    }
  });
  $("#fig-width").addEventListener("input", (e) => {
    $("#fig-width-val").textContent = Number(e.target.value).toFixed(1);
    if (state.figureTarget) {
      state.figureTarget.widthCm = Number(e.target.value);
      const img = document.querySelector(`.block[data-id="${state.figureTarget.id}"] img`);
      if (img) img.style.width = e.target.value + "cm";
      renderPreview();
    }
  });
  $("#fig-caption").addEventListener("input", (e) => {
    if (state.figureTarget) {
      state.figureTarget.caption = e.target.value;
      markDirty();
      renderPreview();
    }
  });
  $("#fig-label").addEventListener("input", (e) => {
    if (state.figureTarget) {
      state.figureTarget.label = e.target.value.trim();
      markDirty();
      refreshLabels().then(renderAll);
    }
  });
  $("#fig-close").onclick = applyFigure;
  $("#fig-delete").onclick = () => {
    if (!state.figureTarget) return;
    state.doc.blocks = state.doc.blocks.filter((b) => b !== state.figureTarget);
    state.figureTarget = null;
    markDirty();
    refreshLabels().then(renderAll);
    $("#figure-popover").classList.add("hidden");
  };

  // table popover
  $("#tbl-resize").onclick = resizeTable;
  $("#tbl-header").addEventListener("change", renderTableGrid);
  $("#tbl-grid").addEventListener("input", () => {});
  $("#tbl-close").onclick = applyTable;
  $("#tbl-delete").onclick = () => {
    if (!state.tableTarget) return;
    state.doc.blocks = state.doc.blocks.filter((b) => b !== state.tableTarget);
    state.tableTarget = null;
    markDirty();
    refreshLabels().then(renderAll);
    $("#table-popover").classList.add("hidden");
  };

  document.addEventListener("paste", (e) => {
    if (activeRichEditor()) return;
    const items = e.clipboardData && e.clipboardData.items;
    if (!items) return;
    for (const item of items) {
      if (item.type && item.type.startsWith("image/")) {
        e.preventDefault();
        const file = item.getAsFile();
        if (file) insertImageBlock(file);
        return;
      }
    }
  });

  // drag & drop docx/image onto the canvas
  const canvas = $("#canvas");
  canvas.addEventListener("dragover", (e) => { e.preventDefault(); });
  canvas.addEventListener("drop", async (e) => {
    e.preventDefault();
    const file = e.dataTransfer.files[0];
    if (!file) return;
    if (file.name.endsWith(".docx")) {
      try {
        await importDocxFile(file);
        toast("docx を取り込みました");
      } catch (err) {
        toast("取り込み失敗: " + err.message, true);
      }
    } else if (file.type.startsWith("image/")) {
      await insertImageBlock(file);
    }
  });

  $("#empty-hint").style.display = "none";
}

async function start() {
  bind();
  try {
    const draft = localStorage.getItem("report-editor-draft");
    await load();
    if (draft && !state.path) {
      try {
        const parsed = JSON.parse(draft);
        if (parsed && parsed.blocks && parsed.blocks.length) {
          if (confirm("前回の編集内容が残っています。復元しますか？")) {
            state.doc = parsed;
            state.lastSavedDoc = "";
          }
        }
      } catch (_) {}
    }
    await refreshLabels();
    renderAll();
  } catch (e) {
    toast("読み込み失敗: " + e.message, true);
  }
}

start();
