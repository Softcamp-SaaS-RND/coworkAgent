// 레일 필터(내부 이름 rail folder) — 만들기 · 연필(이름 · 색 · 삭제) · 필터 메뉴 · 타일을 필터로 옮기기(이 PC 에만 — 상대 · 그룹 타일 보기 묶음).
import { api } from "./core/api.js";
import { $, button, el, ico } from "./core/dom.js";
import { closeFloat, focusAfterFloat, openFloat } from "./core/float.js";
import { state } from "./core/state.js";
import { AGENT_COLORS } from "./logic/agent.js";
import { folderNameError, folderOf, stepTarget } from "./logic/rail.js";
import { stepMove } from "./drag.js";
import { loadFolders, placeInFolder } from "./rail.js";

const item = (icon, text, onclick, cls) => el("button", { type: "button", role: "menuitem", onclick, class: cls }, ico(icon), el("span", { text }));

/// 필터 상자 — 새 필터(`id` 없음 — 이름만) · 연필(이름 · 아이콘 색 7 · 저장 · 삭제) 공용. 거절 문구(빈 이름 · 40자 넘음 · 같은 이름)는 상자 안에.
/// `after(folder)` = 만든 뒤 할 일.
function nameForm(anchor, id, after) {
  const now = id != null ? state.railFolders.find((f) => f.id === id) : null;
  const input = el("input", { id: "folder_name", value: now?.name ?? "", autocomplete: "off", placeholder: "예: 서버 작업", "aria-label": "필터 이름" });
  const msg = el("p", { class: "hint", role: "status" });
  let color = now?.color ?? "white";
  const swatches = now
    ? el(
        "div",
        { class: "swatches", role: "group", "aria-label": "필터 아이콘 색" },
        ...AGENT_COLORS.map((c) =>
          el("button", {
            type: "button",
            class: `swatch ${c}`,
            title: `아이콘 색 ${c}`,
            "aria-label": `아이콘 색 ${c}`,
            "aria-pressed": String(c === color),
            onclick: (ev) => {
              color = c;
              for (const b of swatches.children) b.setAttribute("aria-pressed", String(b === ev.currentTarget));
            },
          }),
        ),
      )
    : "";
  const form = el(
    "form",
    { class: "float-form" },
    el("strong", { text: now ? `필터 ${now.name}` : "새 필터" }),
    input,
    swatches,
    el("p", { class: "hint", text: "상대 · 그룹 타일을 묶어 보는 이 PC 의 레일 필터입니다. 상대에게 보이지 않습니다." }),
    el(
      "div",
      { class: "actions" },
      now ? el("button", { type: "button", class: "danger", text: "삭제", onclick: () => showDelete(id) }) : "",
      button("취소", () => closeFloat(true)),
      el("button", { type: "submit", class: "primary", text: now ? "저장" : "만들기" }),
    ),
    msg,
  );
  form.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const bad = folderNameError(input.value, state.railFolders, id);
    if (bad) {
      msg.textContent = bad;
      return;
    }
    try {
      const f = now
        ? await api("PATCH", `/api/rail-folders/${id}`, { name: input.value, ...(color !== now.color ? { color } : {}) })
        : await api("POST", "/api/rail-folders", { name: input.value });
      closeFloat(false);
      const placed = after ? await after(f) : true;
      if (!after) await loadFolders();
      focusAfterFloat(`#rail_folders [data-drag="rail_folder"][data-id="${f.id}"]`);
      if (placed && !now) $("status_msg").textContent = `필터 ${f.name} 을 만들었습니다`; // 고치기 저장은 문구 없음 — 타일이 바뀐다
    } catch (e) {
      msg.textContent = e.message;
    }
  });
  openFloat(anchor, "dialog", now ? "필터 고치기" : "새 필터", [form]);
  input.focus();
}

/// "+ 필터" — 이름 한 칸 → 만든다(펼친 채).
export function openFolderNew(anchor, after = null) {
  nameForm(anchor, null, after);
}

/// 필터 연필 — 이름 · 색 · 삭제 상자.
export function openFolderEdit(id, anchor) {
  nameForm(anchor, id, null);
}

/// 필터 삭제 확인(한 번) — 필터만 지우고 안의 타일은 원래 묶음으로.
function deleteForm(id) {
  const f = state.railFolders.find((x) => x.id === id);
  return el(
    "div",
    { class: "float-form" },
    el("strong", { text: `필터 ${f?.name ?? ""} 삭제` }),
    el("p", { class: "hint", text: "필터만 지웁니다. 안의 상대 · 그룹 타일은 원래 자리로 돌아갑니다." }),
    el(
      "div",
      { class: "actions" },
      button("취소", () => closeFloat(true)),
      el("button", {
        type: "button",
        class: "danger",
        text: "삭제",
        onclick: async () => {
          closeFloat(false);
          try {
            await api("DELETE", `/api/rail-folders/${id}`);
            $("status_msg").textContent = `필터 ${f?.name ?? ""} 을 지웠습니다`;
          } catch (e) {
            $("status_msg").textContent = "필터 삭제 실패: " + e.message;
          }
          await loadFolders();
          focusAfterFloat("#rail_me");
        },
      }),
    ),
  );
}

/// 떠 있는 상자를 같은 자리에서 삭제 확인으로 바꾼다.
function showDelete(id) {
  $("float").replaceChildren(deleteForm(id));
  $("float").setAttribute("role", "dialog");
  $("float").querySelector("button")?.focus();
}

/// 필터 메뉴 — 고치기(이름 · 색) · 위로 · 아래로 옮기기 · 필터 삭제.
export function openFolderMenu(id, anchor) {
  const items = [
    item("pencil", "이름 · 색 바꾸기", () => {
      closeFloat(false);
      nameForm(liveAnchor(anchor), id, null);
    }),
    el("hr", { class: "menu-sep" }),
  ];
  const order = state.railFolders.map((f) => f.id);
  for (const [text, dir] of [
    ["위로 옮기기", -1],
    ["아래로 옮기기", 1],
  ]) {
    const b = item(dir < 0 ? "arrow-up" : "arrow-down", text, () => {
      closeFloat(false);
      stepMove({ kind: "rail_folder", id, section: null }, dir);
    });
    b.append(el("span", { class: "kbd", "aria-hidden": "true", text: dir < 0 ? "Alt + ↑" : "Alt + ↓" }));
    b.disabled = !stepTarget(order, id, dir);
    items.push(b);
  }
  items.push(
    item("trash", "필터 삭제", () => showDelete(id), "danger-text"),
  );
  openFloat(anchor, "menu", "필터 메뉴", items);
}

/// 필터 타일 우클릭 · 메뉴 키 → 필터 메뉴.
export function folderMenuEvent(ev, id) {
  ev.preventDefault();
  openFolderMenu(id, ev.currentTarget);
}

/// 타일로 초점 — 넣거나 뺀 뒤 다시 그린 그 타일(키보드 사용자가 위치를 잃지 않게). 접힌 필터에 넣어 타일이 안 보이면 그 필터 타일.
const tileSel = (t) => `#rail [data-drag="${t.kind}"][data-id="${t.id}"]`;
const folderSel = (id) => `#rail_folders [data-drag="rail_folder"][data-id="${id}"]`;
function focusTile(t, folder) {
  (document.querySelector(tileSel(t)) ?? (folder != null ? document.querySelector(folderSel(folder)) : null) ?? $("rail_me"))?.focus();
}

/// 메뉴를 연 요소가 그 사이 다시 그려져 떨어져 나갔으면(5초 새로 고침 · 변경 신호) 같은 타일 · 필터의 새 요소 — 상자가 화면 왼쪽 위로 튀지 않게.
function liveAnchor(anchor) {
  if (anchor?.isConnected) return anchor;
  const id = anchor?.dataset?.id;
  const kind = anchor?.dataset?.drag;
  return (kind && id && document.querySelector(`#rail [data-drag="${kind}"][data-id="${id}"]`)) || $("rail_me");
}

/// 타일 메뉴의 필터 항목 — "필터로 옮기기 ▸"(다른 필터 목록 · 새 필터 — 같은 자리에 하위 메뉴로 다시 연다) · 필터 안이면 "필터에서 빼기".
/// `t` = `{kind, id}`(상대 · 그룹).
export function folderMenuItems(t, anchor) {
  const now = folderOf(state.railFolders, t.kind, t.id);
  const sub = item("building", "필터로 옮기기 ▸", () => {
    const targets = state.railFolders.filter((f) => f.id !== now);
    openFloat(liveAnchor(anchor), "menu", "필터로 옮기기", [
      ...targets.map((f) =>
        item("building", f.name, async () => {
          closeFloat(false);
          if (await placeInFolder(t.kind, t.id, f.id)) $("status_msg").textContent = `필터 ${f.name} 에 넣었습니다`;
          focusTile(t, f.id);
        }),
      ),
      ...(targets.length ? [el("hr", { class: "menu-sep" })] : []),
      item("plus", "새 필터 …", () => {
        closeFloat(false);
        openFolderNew(liveAnchor(anchor), async (f) => {
          const ok = await placeInFolder(t.kind, t.id, f.id);
          return ok;
        });
      }),
    ]);
  });
  sub.setAttribute("aria-haspopup", "menu");
  const out = [sub];
  if (now != null)
    out.push(
      item("folder-up", "필터에서 빼기", async () => {
        closeFloat(false);
        if (await placeInFolder(t.kind, t.id, null)) $("status_msg").textContent = "필터에서 뺐습니다";
        focusTile(t, null);
      }),
    );
  return out;
}

$("rail_folder_add").addEventListener("click", (ev) => openFolderNew(ev.currentTarget));
