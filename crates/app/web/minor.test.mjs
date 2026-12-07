// #1z-26 화면 자잘한 고침 — DOM 없는 logic/ 함수.
import test from "node:test";
import assert from "node:assert/strict";
import { RAIL_W, clampRailW, railSize, railWidthFor } from "./js/logic/rail.js";
import { TITLE_COLORS, headKindIcon, kindTagOf, rowHead, titleColorClass } from "./js/logic/conv.js";
import { runSteps, stepNow } from "./js/logic/message.js";
import { headList } from "./js/logic/request.js";
import { forgetAsk } from "./js/logic/peer.js";
import { AGENT_COLORS } from "./js/logic/agent.js";

test("레일 폭 — 놓은 폭 그대로(64 ~ 360 으로 자름 · 정수), 120 부터 작은 아이콘, 키 · 타일 크기 = 72 · 168", () => {
  assert.deepEqual([63, 64, 119.4, 200, 360, 361, -5, 9999].map(clampRailW), [64, 64, 119, 200, 360, 360, 64, 360]);
  assert.deepEqual([64, 119, 120, 360].map(railSize), ["normal", "normal", "small", "small"]);
  assert.deepEqual([railWidthFor("normal"), railWidthFor("small"), railWidthFor("x")], [72, 168, 72]);
  assert.deepEqual([RAIL_W.min, RAIL_W.max, RAIL_W.split], [64, 360, 120]);
});

test("대화 머리 유형 아이콘 — 내가 문의한 대화는 없음, 받은 = 로봇 · 공유 = 눈", () => {
  assert.deepEqual(["out", "in", "shared"].map((dir) => headKindIcon({ dir })), [null, "bot", "eye"]);
});

test("대화 이름 글자색 — 기본 + 아이콘 색 여섯(흰색 아님), 목록 밖 값 = 기본", () => {
  assert.deepEqual(TITLE_COLORS, AGENT_COLORS.slice(0, 6));
  assert.ok(!TITLE_COLORS.includes("white"));
  assert.equal(titleColorClass("peer-3"), "tc-peer-3");
  assert.deepEqual(["", null, undefined, "white", "red"].map(titleColorClass), ["", "", "", "", ""]);
});

test("사이드바 줄 머리 — 보낸 = 상대 에이전트 아이콘(모르면 로봇) · 받은 = 내 에이전트 색 · 아이콘 · 공유 = 눈", () => {
  const mine = [{ name: "review", color: "peer-2", icon: "ai_03" }];
  const icons = new Map([["guide", "ai_07"]]);
  assert.deepEqual(rowHead({ dir: "out", agent: "guide" }, mine, icons), { color: undefined, icon: "ai_07" });
  assert.deepEqual(rowHead({ dir: "out", agent: "모름" }, mine, icons), { color: undefined, icon: undefined }, "모르면 로봇");
  assert.deepEqual(rowHead({ dir: "out", agent: "guide" }, mine, undefined), { color: undefined, icon: undefined }, "목록을 아직 못 받음");
  assert.deepEqual(rowHead({ dir: "in", agent: "review" }, mine, icons), { color: "peer-2", icon: "ai_03" });
  assert.deepEqual(rowHead({ dir: "shared", agent: "guide" }, mine, icons), { chip: true });
});

test("진행 요약 — 지금 단계(진행 중 · 실패), 다 끝났으면 마지막 단계, 글자 그대로", () => {
  const req = { id: 1, author: "human", mine: true, state: "sent", created_at: 0 };
  assert.equal(stepNow(runSteps({ request: req, reply: null })).title, "대기열");
  assert.equal(stepNow(runSteps({ request: { ...req, state: "running" }, reply: null })).title, "실행 중");
  assert.deepEqual(stepNow(runSteps({ request: req, reply: { state: "error", created_at: 1 } })), { title: "실패", state: "fail" });
  assert.deepEqual(stepNow(runSteps({ request: req, reply: { state: "done", created_at: 1 } })), { title: "응답 받음", state: "done" });
  assert.deepEqual(stepNow("요청 없음"), { title: "요청 없음", state: "" });
});

test("머리 '북마크' · '요청' 목록 — 최근 글부터, 본문 한 줄 · 시각(요청은 상태), 0건 빈 목록", () => {
  const ms = [
    { id: 1, author: "human", request: true, req_state: "wait", text: "첫 요청\n둘째 줄", created_at: 100, saved: true },
    { id: 2, author: "agent", text: "답", created_at: 200, saved: true },
    { id: 3, author: "human", request: true, req_state: "done", text: "둘째 요청", created_at: 300 },
  ];
  assert.deepEqual(headList(ms, "saved").map((r) => [r.id, r.text]), [[2, "답"], [1, "첫 요청 둘째 줄"]]);
  assert.deepEqual(headList(ms, "req").map((r) => r.id), [3, 1]);
  assert.match(headList(ms, "req")[0].sub, /^요청 · 완료 · /);
  assert.deepEqual(headList([], "saved"), []);
  assert.deepEqual(headList([{ id: 9, author: "human", text: "x" }], "req"), []);
});

test("페어링 해제 상대 기록 삭제 확인 — 이 PC 에서만 · 되돌릴 수 없음", () => {
  const t = forgetAsk("김팀장");
  assert.ok(t.startsWith("김팀장와(과)의 대화 기록"));
  for (const w of ["이 PC 에서", "되돌릴 수 없습니다", "상대에게 알리지 않으며"]) assert.ok(t.includes(w), w);
});

test("세부정보 절 순서 — 메모(맨 위 · 펼침) · 대화 정보 · 관람자 · 에이전트 폴더 · 요청 · 북마크 · 진행(접힘, 안에 진행 단계 + 이 PC 실행)", async () => {
  const { readFileSync } = await import("node:fs");
  const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  const from = html.indexOf('<div class="detail-body">');
  const body = html.slice(from, html.indexOf("</aside>", from));
  const at = ["detail_memo_sec", "info_rows", "detail_share_sec", "detail_files_sec", "detail_req_sec", "detail_saved_sec", "detail_progress"].map((id) => body.indexOf(`id="${id}"`));
  assert.ok(at.every((x) => x > 0), JSON.stringify(at));
  assert.deepEqual([...at].sort((a, b) => a - b), at);
  const p0 = body.indexOf('<details id="detail_progress"');
  const prog = body.slice(p0, body.indexOf("</details>", p0));
  assert.ok(/<details id="detail_memo_sec"[^>]*\sopen/.test(body), "메모 처음 펼침");
  assert.ok(!/<details id="detail_progress"[^>]*\sopen/.test(prog), "처음 접힘");
  assert.ok(prog.includes('id="detail_steps"') && prog.includes('id="detail_runs"'), "진행 안에 단계 + 이 PC 실행");
});

test("개요 유형 칩 — 보낸 = 보냄 ↑ · 받은 = 받음 ↓ · 공유 = 관람(아이콘 + 글자), 모르는 방향 = 없음", () => {
  assert.deepEqual(kindTagOf({ dir: "out" }), { text: "보냄", icon: "arrow-up" });
  assert.deepEqual(kindTagOf({ dir: "in" }), { text: "받음", icon: "arrow-down" });
  assert.deepEqual(kindTagOf({ dir: "shared" }), { text: "관람", icon: "eye" });
  assert.equal(kindTagOf({ dir: "x" }), null);
  assert.equal(kindTagOf(null), null);
});
