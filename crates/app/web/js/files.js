// 세부정보 '에이전트 폴더' — 대화 에이전트 작업 폴더 트리(펼칠 때 그 단계만 읽음 · 새로 고침), 파일을 고르면 파일 보기 팝업.
import { api } from "./core/api.js";
import { $, el, ico, unchanged } from "./core/dom.js";
import { fileSize } from "./logic/format.js";
import { FILES_MORE, filesText, joinPath } from "./logic/viewer.js";
import { openFile } from "./viewer.js";

/// 트리 상태 — 대화 id 에 묶여 세부정보 다시 그리기 밖에 산다. `dirs` = 경로 → `{ entries, more }` · `{ error }` · `{ loading }`, `open` = 펼친 폴더.
/// `gen` = 경로 → 마지막 읽기 순번(늦게 온 앞 응답은 버린다), `epoch` = 대화를 바꾸거나 새로 고칠 때마다 올린다.
const view = { conv: null, open: false, dirs: new Map(), expanded: new Set(), ver: 0, gen: new Map(), epoch: 0, seq: 0 };

function reset(convId) {
  Object.assign(view, { conv: convId, open: false, dirs: new Map(), expanded: new Set(), gen: new Map() });
  view.epoch++;
  view.ver++;
}

/// 세부정보를 그릴 때마다 — 대화가 바뀌었으면 접고 비운다, 공유 사본이면 절을 숨긴다.
export function renderFiles(conv) {
  const sec = $("detail_files_sec");
  sec.hidden = conv.dir === "shared";
  if (view.conv !== conv.id) reset(conv.id);
  if (sec.hidden) return;
  draw(conv);
}

/// 폴더 한 단계 읽기 — 응답이 왔을 때 대화가 바뀌었거나(새로 고침 포함) 같은 경로를 더 새로 읽는 중이면 버린다.
async function load(conv, path) {
  const mine = ++view.seq;
  const epoch = view.epoch;
  view.gen.set(path, mine);
  view.dirs.set(path, { loading: true });
  view.ver++;
  draw(conv);
  let next;
  try {
    const r = await api("GET", `/api/conversations/${conv.id}/files?path=${encodeURIComponent(path)}`);
    next = { entries: r.entries ?? [], more: !!r.more };
  } catch (e) {
    next = { error: e.message };
  }
  if (view.conv !== conv.id || view.epoch !== epoch || view.gen.get(path) !== mine) return;
  view.dirs.set(path, next);
  view.ver++;
  draw(conv);
}

function toggleSection(conv) {
  view.open = !view.open;
  view.ver++;
  if (view.open && (!view.dirs.has("") || view.dirs.get("").error)) load(conv, "");
  else draw(conv);
}

function toggleDir(conv, path) {
  if (view.expanded.has(path)) view.expanded.delete(path);
  else {
    view.expanded.add(path);
    if (!view.dirs.has(path) || view.dirs.get(path).error) load(conv, path);
  }
  view.ver++;
  draw(conv);
}

/// 새로 고침 — 받은 목록을 비우고 폴더 자신 · 펼친 폴더를 차례로 다시 읽는다(상대 PC 에 한 번에 하나 — 연결 한도). 그 사이 대화를 바꾸면 멈춘다.
async function refresh(conv) {
  view.epoch++;
  const epoch = view.epoch;
  view.dirs = new Map();
  view.gen = new Map();
  view.open = true;
  for (const p of ["", ...view.expanded]) {
    if (view.conv !== conv.id || view.epoch !== epoch) return;
    await load(conv, p);
  }
}

/// 한 단계 줄들 — 들여쓰기는 깊이만큼.
function rows(conv, path, depth) {
  const d = view.dirs.get(path);
  const pad = { style: `padding-left: calc(${depth} * var(--sp-4))` };
  if (!d || d.loading) return [el("li", { class: "hint", ...pad, text: "불러오는 중 …" })];
  if (d.error) return [el("li", { class: "hint files-err", ...pad, text: filesText(d.error) })];
  if (!d.entries.length && depth === 0) return [el("li", { class: "hint", ...pad, text: "빈 폴더" })];
  const out = [];
  for (const e of d.entries) {
    const p = joinPath(path, e.name);
    if (e.dir) {
      const open = view.expanded.has(p);
      out.push(
        el(
          "li",
          { ...pad },
          el(
            "button",
            { type: "button", class: "file-row dir", "aria-expanded": String(open), title: p, "data-path": p, onclick: () => toggleDir(conv, p) },
            ico(open ? "arrow-down" : "folder"),
            el("span", { class: "file-name", text: e.name }),
          ),
        ),
      );
      if (open) out.push(...rows(conv, p, depth + 1));
    } else {
      out.push(
        el(
          "li",
          { ...pad },
          el(
            "button",
            { type: "button", class: "file-row", title: p, "data-path": p, onclick: (ev) => openFile(conv, p, ev.currentTarget) },
            ico("file"),
            el("span", { class: "file-name", text: e.name }),
            el("span", { class: "file-size", text: fileSize(e.size) }),
          ),
        ),
      );
    }
  }
  if (d.more) out.push(el("li", { class: "hint", ...pad, text: FILES_MORE }));
  return out;
}

function draw(conv) {
  const btn = $("detail_files_toggle");
  btn.setAttribute("aria-expanded", String(view.open));
  btn.onclick = () => toggleSection(conv);
  $("detail_files_refresh").hidden = !view.open;
  $("detail_files_refresh").onclick = () => refresh(conv);
  const list = $("detail_files");
  list.hidden = !view.open;
  if (unchanged(list, JSON.stringify([view.conv, view.ver]))) return;
  // 다시 그려도 키보드 위치를 잃지 않게 — 같은 경로의 줄로 초점을 돌린다.
  const at = list.contains(document.activeElement) ? document.activeElement.dataset.path : null;
  list.replaceChildren(...(view.open ? rows(conv, "", 0) : []));
  if (at != null) [...list.querySelectorAll(".file-row")].find((b) => b.dataset.path === at)?.focus();
}
