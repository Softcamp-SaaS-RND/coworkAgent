// 에이전트 폴더 보기 — 확장자별 보기 종류 · 팝업 쌓임 모델 · 안내 문구. DOM 없음(node 시험).
import { route } from "./shell.js";

/// 확장자 → 하이라이트 언어(실행 파일에 든 highlight.js common 묶음이 아는 이름만). 없는 확장자 = 고정폭 원문.
export const CODE_LANGS = {
  rs: "rust",
  js: "javascript", mjs: "javascript", cjs: "javascript", jsx: "javascript",
  ts: "typescript", tsx: "typescript", mts: "typescript", cts: "typescript",
  py: "python", java: "java", kt: "kotlin", kts: "kotlin",
  c: "c", h: "c", cpp: "cpp", cc: "cpp", cxx: "cpp", hpp: "cpp", hh: "cpp",
  cs: "csharp", go: "go", rb: "ruby", php: "php", swift: "swift", lua: "lua", pl: "perl", r: "r",
  m: "objectivec", mm: "objectivec", vb: "vbnet",
  sh: "bash", bash: "bash", zsh: "bash",
  sql: "sql", css: "css", scss: "scss", less: "less",
  json: "json", jsonc: "json", yaml: "yaml", yml: "yaml", toml: "ini", ini: "ini", cfg: "ini", conf: "ini",
  xml: "xml", svg: "xml", xaml: "xml", csproj: "xml", vcxproj: "xml", props: "xml",
  graphql: "graphql", gql: "graphql", diff: "diff", patch: "diff", mk: "makefile",
};

const MARKDOWN = ["md", "markdown"];
const HTML = ["html", "htm"];

/// 파일 이름 → 보기 종류 — `markdown`(뷰어) · `html`(격리 프레임) · `code`(하이라이트, `lang`) · `text`(고정폭).
/// 렌더링하는 종류(markdown · html)는 `rawLang` 으로 원문을 하이라이트한다.
export function viewKind(name) {
  const base = String(name ?? "").split("/").pop();
  if (base === "Makefile" || base === "makefile") return { kind: "code", lang: "makefile" };
  if (base === "Dockerfile") return { kind: "text" };
  const dot = base.lastIndexOf(".");
  const ext = dot > 0 ? base.slice(dot + 1).toLowerCase() : "";
  if (MARKDOWN.includes(ext)) return { kind: "markdown", rawLang: "markdown" };
  if (HTML.includes(ext)) return { kind: "html", rawLang: "xml" };
  if (Object.hasOwn(CODE_LANGS, ext)) return { kind: "code", lang: CODE_LANGS[ext] };
  return { kind: "text" };
}

/// 코드 블록 언어 표시(```lang) → 하이라이트 언어 — 확장자 표 · 언어 이름 그대로 둘 다 받는다. 모르면 `null`.
export function fenceLang(tag) {
  const t = String(tag ?? "").trim().toLowerCase();
  if (!t) return null;
  if (Object.hasOwn(CODE_LANGS, t)) return CODE_LANGS[t];
  const names = new Set(Object.values(CODE_LANGS));
  if (names.has(t)) return t;
  const alias = { javascript: "javascript", typescript: "typescript", shell: "bash", html: "xml", markdown: "markdown", md: "markdown", rust: "rust", python: "python" };
  return Object.hasOwn(alias, t) ? alias[t] : null;
}

/// 폴더 안 경로 잇기 — 빈 부모 = 폴더 자신.
export function joinPath(parent, name) {
  return parent ? `${parent}/${name}` : name;
}

/// 오류 코드 → 화면 문구(정해진 문구만 — 경로 · 원인 없음).
export const FILES_TEXT = {
  files_off: "상대가 이 에이전트의 폴더 보기를 허용하지 않았습니다",
  old_peer: "상대 앱이 이 기능을 모르는 버전입니다",
  binary: "미리 볼 수 없는 파일입니다(텍스트 · 1 MiB 이하만)",
  too_large: "미리 볼 수 없는 파일입니다(텍스트 · 1 MiB 이하만)",
  changed: "파일이 바뀌었습니다 — 다시 열기",
  files_denied: "열 수 없는 항목입니다",
};
/// 그 밖 오류(닿지 않음 등).
export const FILES_FAIL = "폴더를 읽지 못했습니다 — 새로 고침으로 다시 시도";
/// 목록이 잘렸을 때 끝 줄.
export const FILES_MORE = "항목이 많아 앞 1,000개만 보입니다";
/// 모두 고정한 팝업이 가득 찼을 때.
export const VIEWER_FULL = "고정한 파일 보기가 가득 찼습니다(8개) — 하나를 닫거나 고정을 푼 뒤 여세요";

export function filesText(code) {
  return typeof code === "string" && Object.hasOwn(FILES_TEXT, code) ? FILES_TEXT[code] : FILES_FAIL;
}

/// 팝업 상한.
export const MAX_VIEWERS = 8;

/// 팝업 열쇠 — 같은 대화 · 같은 경로는 한 팝업.
export function viewerKey(conv, path) {
  return `${conv}:${path}`;
}

/// 쌓임 순서(아래 → 위) — 핀 없는 것들 < 핀 있는 것들, 각 무리 안은 최근에 올린 것이 위. 항목 = `{ key, pinned, seq }`.
export function stackOrder(list) {
  return [...list].sort((a, b) => Number(a.pinned) - Number(b.pinned) || a.seq - b.seq).map((v) => v.key);
}

/// 맨 위 팝업 열쇠(없으면 `null`) — ESC 가 닫는 것.
export function topViewer(list) {
  return stackOrder(list).at(-1) ?? null;
}

/// 팝업 열기 — 이미 있으면 맨 위로(`raised`), 새로 열면 상한을 넘을 때 가장 오래된 핀 없는 것을 닫는다(`closed`), 모두 핀이면 거절(`refused`).
/// 돌려주는 `list` 가 새 목록, `seq` 는 다음 순번.
export function openViewer(list, key, seq, max = MAX_VIEWERS) {
  if (list.some((v) => v.key === key)) return { list: list.map((v) => (v.key === key ? { ...v, seq } : v)), raised: key, closed: [], refused: false };
  let next = [...list];
  const closed = [];
  while (next.length >= max) {
    const old = next.filter((v) => !v.pinned).sort((a, b) => a.seq - b.seq)[0];
    if (!old) return { list, raised: null, closed: [], refused: true };
    next = next.filter((v) => v.key !== old.key);
    closed.push(old.key);
  }
  next.push({ key, pinned: false, seq });
  return { list: next, raised: null, closed, refused: false };
}

/// 맨 위로.
export function raiseViewer(list, key, seq) {
  return list.map((v) => (v.key === key ? { ...v, seq } : v));
}

/// 핀 꽂기 · 빼기.
export function pinViewer(list, key, on) {
  return list.map((v) => (v.key === key ? { ...v, pinned: !!on } : v));
}

/// 닫기.
export function closeViewer(list, key) {
  return list.filter((v) => v.key !== key);
}

/// 다른 대화 · 화면으로 옮겼을 때 닫을 것 — 핀 없는 팝업 전부.
export function leaveViewers(list) {
  return list.filter((v) => !v.pinned).map((v) => v.key);
}

/// 화면 열쇠 — 같은 대화 안 글 고르기(`#c/{id}/m/{글}`)는 같은 화면, 다른 대화 · 다른 화면은 다른 열쇠.
export function screenKey(hash) {
  const r = route(hash);
  return r.view === "conversation" ? `c/${r.id}` : JSON.stringify(r);
}
