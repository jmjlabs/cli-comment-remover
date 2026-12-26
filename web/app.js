import init, { remove_comments } from "./pkg/cli_comment_remover.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const inputEl = document.getElementById("inputText");
const styleSel = document.getElementById("styleSel");
const styleBadge = document.getElementById("styleBadge");
const mIn = document.getElementById("mIn");
const mOut = document.getElementById("mOut");
const mSaved = document.getElementById("mSaved");
let ready = false;

const PRESETS = {
  rust: {
    style: "cstyle",
    text: 'let url = "https://example.com // keep me"; // strip this\n/* multi-line\n   block comment */\nlet answer = 42; // inline\n',
  },
  python: {
    style: "hash",
    text: '# file header\ncolor = "#1B634B" # trailing comment\nprint(color)\n',
  },
  urls: {
    style: "cstyle",
    text: 'const API = "https://api.example.com/*v1*/items"; // endpoint\nconst PATH = \'a//b\';\n',
  },
};

function run() {
  if (!ready) return;
  const out = remove_comments(inputEl.value, styleSel.value);
  const enc = new TextEncoder();
  const inLen = enc.encode(inputEl.value).length;
  const outLen = enc.encode(out).length;
  styleBadge.textContent = styleSel.value === "hash" ? "Hash (#)" : "C-Style (//, /* */)";
  terminalEl.textContent = out;
  mIn.textContent = inLen.toLocaleString();
  mOut.textContent = outLen.toLocaleString();
  mSaved.textContent = `${inLen - outLen} B`;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    styleSel.value = p.style;
    inputEl.value = p.text;
    run();
  });
}
inputEl.addEventListener("input", run);
styleSel.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
