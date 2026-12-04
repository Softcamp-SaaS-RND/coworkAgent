// 파일 보기 팝업 — 웹UI 안에 떠 있는 창(여러 개 · 끌기 · ESC 맨 위 · × · 고정핀), 확장자별 렌더링(Markdown · 격리 HTML · 하이라이트 · 원문).
import { api } from "./core/api.js";
import { $, el, ico, lead } from "./core/dom.js";
import { htmlSrcdoc } from "./logic/markdown.js";
import {
  VIEWER_FULL,
  closeViewer,
  fenceLang,
  filesText,
  leaveViewers,
  openViewer,
  pinViewer,
  raiseViewer,
  screenKey,
  stackOrder,
  topViewer,
  viewKind,
  viewerKey,
} from "./logic/viewer.js";
import { markdownEl } from "./conv.js";

/// 쌓임 모델(`logic/viewer.js`) · 열쇠 → 요소 · 연 곳 · 연 화면(hash).
let stack = [];
let seq = 1;
const boxes = new Map();

/// 하이라이트 — 실행 파일에 든 highlight.js(`/vendor/`, 전역 `hljs`)가 아는 언어만. 결과는 라이브러리가 이스케이프한 HTML.
function highlighted(text, lang) {
  const code = el("code", { class: "hljs" });
  const hl = globalThis.hljs;
  if (lang && hl?.getLanguage(lang)) code.innerHTML = hl.highlight(text, { language: lang, ignoreIllegals: true }).value;
  else code.textContent = text;
  return el("pre", { class: "viewer-code" }, code);
}

/// Markdown 뷰어 — 대화 말풍선과 같은 렌더러(링크 글자만 · 그림 없음), 언어 표시가 있는 코드 블록은 하이라이트.
function markdownView(text) {
  const box = markdownEl(text);
  for (const code of box.querySelectorAll("pre > code[data-lang]")) {
    const lang = fenceLang(code.dataset.lang);
    if (lang && globalThis.hljs?.getLanguage(lang)) {
      code.innerHTML = globalThis.hljs.highlight(code.textContent, { language: lang, ignoreIllegals: true }).value;
      code.classList.add("hljs");
    }
  }
  return box;
}

/// HTML — 대화 HTML 본문과 같은 격리(sandbox · CSP — 스크립트 · 폼 · 같은 출처 · 외부 리소스 차단).
function htmlView(text) {
  const frame = el("iframe", { class: "viewer-html", sandbox: "", title: "HTML 보기(격리)", referrerpolicy: "no-referrer" });
  frame.srcdoc = htmlSrcdoc(text);
  return frame;
}

/// 본문 — 보기 종류별. 렌더링하는 종류는 "원문" 단추로 하이라이트한 원문과 바꾼다.
function bodyOf(path, text) {
  const v = viewKind(path);
  if (v.kind === "code") return { view: highlighted(text, v.lang) };
  if (v.kind === "text") return { view: el("pre", { class: "viewer-code" }, el("code", { text })) };
  const view = v.kind === "markdown" ? markdownView(text) : htmlView(text);
  return { view, raw: highlighted(text, v.rawLang) };
}

/// z 순서 · 핀 표시를 모델대로.
function restack() {
  const order = stackOrder(stack);
  order.forEach((key, i) => {
    const box = boxes.get(key);
    if (!box) return;
    box.style.zIndex = String(20 + i);
    const pinned = stack.find((v) => v.key === key)?.pinned;
    box.classList.toggle("pinned", !!pinned);
    box.querySelector(".viewer-pin")?.setAttribute("aria-pressed", String(!!pinned));
  });
}

function raise(key) {
  stack = raiseViewer(stack, key, seq++);
  restack();
}

/// 팝업 닫기 — 연 곳이 남아 있으면 초점을 돌린다.
function close(key, refocus) {
  const box = boxes.get(key);
  stack = closeViewer(stack, key);
  boxes.delete(key);
  if (box) {
    box.remove();
    if (refocus && box._from?.isConnected) box._from.focus();
  }
  restack();
}

/// ESC — 맨 위 팝업을 닫았으면 참(다른 ESC 처리 없음).
export function closeTopViewer() {
  const key = topViewer(stack);
  if (key == null) return false;
  close(key, true);
  return true;
}

/// 머리를 끌어 옮기기 — 화면 밖으로 나가지 않는다.
function dragBy(head, box) {
  head.addEventListener("pointerdown", (ev) => {
    if (ev.button !== 0 || ev.target.closest("button")) return;
    ev.preventDefault();
    const r = box.getBoundingClientRect();
    const dx = ev.clientX - r.left;
    const dy = ev.clientY - r.top;
    head.setPointerCapture(ev.pointerId);
    const move = (e) => {
      const x = Math.min(Math.max(0, e.clientX - dx), window.innerWidth - 80);
      const y = Math.min(Math.max(0, e.clientY - dy), window.innerHeight - 40);
      box.style.left = x + "px";
      box.style.top = y + "px";
    };
    const up = () => {
      head.removeEventListener("pointermove", move);
      for (const t of ["pointerup", "pointercancel", "lostpointercapture"]) head.removeEventListener(t, up);
    };
    head.addEventListener("pointermove", move);
    for (const t of ["pointerup", "pointercancel", "lostpointercapture"]) head.addEventListener(t, up);
  });
}

/// 파일 보기 열기 — 같은 대화 · 같은 경로면 그 팝업을 맨 위로.
export async function openFile(conv, path, from) {
  const key = viewerKey(conv.id, path);
  const r = openViewer(stack, key, seq++);
  if (r.refused) {
    $("status_msg").textContent = VIEWER_FULL;
    return;
  }
  stack = r.list;
  for (const k of r.closed) close(k, false);
  if (r.raised) {
    restack();
    boxes.get(key)?.querySelector(".viewer-body")?.focus();
    return;
  }
  const name = path.split("/").pop();
  const body = el("div", { class: "viewer-body", tabindex: "0", "aria-live": "polite" }, el("p", { class: "hint", text: "불러오는 중 …" }));
  const rawBtn = el("button", { type: "button", class: "small viewer-raw", "aria-pressed": "false", hidden: true }, lead("code"), "원문");
  const copyBtn = el("button", { type: "button", class: "small viewer-copy", disabled: true }, lead("copy"), "복사");
  const pinBtn = el("button", { type: "button", class: "icon-btn viewer-pin", title: "고정 — 늘 위에 · 다른 대화로 가도 남음", "aria-label": "고정", "aria-pressed": "false" }, ico("pin"));
  const xBtn = el("button", { type: "button", class: "icon-btn", title: "닫기", "aria-label": "닫기" }, ico("x"));
  const head = el(
    "header",
    { class: "viewer-head" },
    ico("file"),
    el("span", { class: "viewer-title", title: path, text: name }),
    rawBtn,
    copyBtn,
    pinBtn,
    xBtn,
  );
  const box = el("section", { class: "viewer", role: "dialog", "aria-label": `파일 보기 ${name}` }, head, body);
  box._from = from;
  box._screen = screenKey(location.hash);
  const n = boxes.size;
  box.style.left = Math.min(120 + n * 28, window.innerWidth - 360) + "px";
  box.style.top = Math.min(80 + n * 28, window.innerHeight - 240) + "px";
  box.addEventListener("pointerdown", () => raise(key), true);
  box.addEventListener("focusin", () => {
    if (topViewer(stack) !== key) raise(key);
  });
  pinBtn.addEventListener("click", () => {
    const on = !stack.find((v) => v.key === key)?.pinned;
    stack = pinViewer(stack, key, on);
    restack();
  });
  xBtn.addEventListener("click", () => close(key, true));
  dragBy(head, box);
  boxes.set(key, box);
  $("viewers").append(box);
  restack();
  body.focus();
  await loadInto(conv, path, key, { body, rawBtn, copyBtn });
}

/// 본문 받기 · 그리기 — 그 사이 닫혔거나 더 새 받기가 시작됐으면 버린다. 그리기가 실패하면(렌더러 오류) 고정폭 원문으로.
async function loadInto(conv, path, key, { body, rawBtn, copyBtn }) {
  const box = boxes.get(key);
  if (!box) return;
  const gen = (box._gen = (box._gen ?? 0) + 1);
  const live = () => boxes.get(key) === box && box._gen === gen;
  rawBtn.hidden = true;
  rawBtn.setAttribute("aria-pressed", "false");
  copyBtn.disabled = true;
  let data;
  try {
    data = await api("GET", `/api/conversations/${conv.id}/file?path=${encodeURIComponent(path)}`);
  } catch (e) {
    if (!live()) return;
    const msg = el("p", { class: "hint", text: filesText(e.message) });
    const again = e.message === "changed" ? [el("button", { type: "button", class: "small", onclick: () => reload(conv, path, key) }, lead("refresh"), "다시 열기")] : [];
    body.replaceChildren(msg, ...again);
    return;
  }
  if (!live()) return;
  let view;
  let raw;
  try {
    ({ view, raw } = bodyOf(path, data.text));
  } catch {
    view = el("pre", { class: "viewer-code" }, el("code", { text: data.text }));
    raw = null;
  }
  body.replaceChildren(view, ...(raw ? [raw] : []));
  if (raw) {
    raw.hidden = true;
    rawBtn.hidden = false;
    rawBtn.onclick = () => {
      const on = raw.hidden;
      raw.hidden = !on;
      view.hidden = on;
      rawBtn.setAttribute("aria-pressed", String(on));
    };
  }
  copyBtn.disabled = false;
  copyBtn.onclick = async () => {
    try {
      await navigator.clipboard.writeText(data.text);
      $("status_msg").textContent = "복사함";
    } catch (e) {
      $("status_msg").textContent = "복사 실패: " + e.message;
    }
  };
}

/// "다시 열기" — 같은 팝업에 다시 받는다(앞 받기의 늦은 답은 버려진다).
function reload(conv, path, key) {
  const box = boxes.get(key);
  if (!box) return;
  const parts = { body: box.querySelector(".viewer-body"), rawBtn: box.querySelector(".viewer-raw"), copyBtn: box.querySelector(".viewer-copy") };
  parts.body.replaceChildren(el("p", { class: "hint", text: "불러오는 중 …" }));
  loadInto(conv, path, key, parts);
}

// 다른 대화 · 화면으로 가면 핀 없는 팝업을 닫는다(연 화면 그대로면 둔다).
window.addEventListener("hashchange", () => {
  const now = screenKey(location.hash);
  for (const key of leaveViewers(stack)) if (boxes.get(key)?._screen !== now) close(key, false);
});
