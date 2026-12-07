// 떠 있는 상자(메뉴 · 이름 · 대화 추가) — 열기 · 닫기 · 초점 돌려주기.
import { $ } from "./dom.js";

export let floatFrom = null; // 떠 있는 상자를 연 요소 — 닫으면 초점을 돌려준다

/// 떠 있는 상자 — `anchor` 옆(레일이면 오른쪽, 그 밖은 아래)에 연다. 레일은 넘치면 잘리므로 화면 기준(`position: fixed`)으로 둔다.
export function openFloat(anchor, role, label, children) {
  const box = $("float");
  delete box.dataset.headList; // 머리 목록 표시는 그 목록을 연 쪽이 다시 단다
  box.replaceChildren(...children);
  Object.assign(box, { hidden: false });
  box.setAttribute("role", role);
  box.setAttribute("aria-label", label);
  floatFrom = anchor;
  const r = anchor.getBoundingClientRect();
  const side = anchor.closest("#rail") != null && window.matchMedia("(min-width: 721px)").matches; // 좁은 화면의 가로 레일은 아래로 연다
  placeFloat(side ? $("rail").getBoundingClientRect().right + 8 : r.left, side ? r.top : r.bottom + 4); // 레일 메뉴 = 레일 밖, 누른 자리와 같은 높이
  box.querySelector("input, button")?.focus();
}

/// 상자를 (`x`, `y`)에 두되 보이는 칸(페이지 스크롤바 뺀 `clientWidth` · `clientHeight`) 안 8px 여백으로 자른다. 앞 자리(`left`)에 눌린 폭으로 재지 않게
/// 먼저 0 에 두고 제 폭 · 높이를 잰다 — 펼침으로 길어지거나 세로 스크롤바로 넓어질 때도 이것으로 다시 둔다.
export function placeFloat(x, y) {
  const box = $("float");
  box.style.left = "0px";
  box.style.top = "0px";
  const { clientWidth: vw, clientHeight: vh } = document.documentElement;
  box.style.left = Math.max(8, Math.min(x, vw - box.offsetWidth - 8)) + "px";
  box.style.top = Math.max(8, Math.min(y, vh - box.offsetHeight - 8)) + "px";
}

/// 상자 닫기 — `refocus` 면 연 요소로(다시 그려져 없으면 '나' 타일로) 초점을 돌린다. 바깥을 눌러 닫을 때는 누른 곳에 초점이 간다(돌리지 않음).
export function closeFloat(refocus) {
  delete $("float").dataset.headList;
  $("float").hidden = true;
  $("float").replaceChildren();
  if (refocus) (floatFrom?.isConnected ? floatFrom : $("rail_me")).focus();
  floatFrom = null;
}

/// 대화 머리 '북마크' · '요청' 목록(`data-head-list`)이 떠 있으면 닫는다 — 다른 화면 · 대화로 옮길 때(해시 이동 · 레일 · 사이드바 누름).
export function closeHeadList() {
  if ($("float").dataset.headList != null) closeFloat(false);
}

/// 작업 뒤 초점 — 다시 그린 새 요소(`sel`)가 있으면 거기, 없으면 `fallback`(키보드 사용자가 위치를 잃지 않게).
export function focusAfterFloat(sel, fallback = "rail_me") {
  (document.querySelector(sel) ?? $(fallback))?.focus();
}
