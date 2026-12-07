# eval.md — 1z-26.ui-minor 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: 9c2617e037dad3b6571d03c66d5398248fbb315b

- [x] E1: A1·A3·A5·A8 저장 — 스키마 35(필터 색 기본 흰색 · 대화 글자색 열) · 새 에이전트 · 상대 · 그룹 · 필터 처음 색 white · 34 → 35 업그레이드에 있던 색 그대로 · 레일 폭 읽기(범위 밖 = 없음) · 대화 글자색 쓰기 / 지우기 · 해제 상대 대화 지우기(페어링 상대 거절)
  CHECK: cargo test -p an-core --test ui_minor
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

- [x] E2: A1·A5·A6·A8 API — `ui_rail_width` 64 · 360 받음 · 63 · 361 400 · 필터 PATCH `color` 7 받음 · 그 밖 400 · 대화 PATCH `title_color` 받음 · 지움 · 틀린 값 400 · title · starred 응답 키 그대로 · `POST /api/peers/{id}/forget` 해제 상대 204(대화 · 글 사라짐) · 페어링 상대 409
  CHECK: cargo test -p coworkagent-app --test ui_minor_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

- [x] E3: A1·A7·A9·A10·A11 화면 로직 — 레일 폭 자르기(63 → 64 · 361 → 360) · 모양(119 크게 · 120 작게) · 키 폭(72 · 168) · 사이드바 줄 머리 결정(보낸 = 상대 아이콘 · 모르면 로봇 · 받은 = 내 에이전트 · 공유 = 눈) · 진행 요약(지금 단계) · 북마크 / 요청 목록 줄(0건 "없음") · 머리 유형 아이콘(out 없음 · in · shared 그대로)
  CHECK: node --test --test-reporter=tap crates/app/web/minor.test.mjs
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

- [x] E4: A2·A4·A5·A8·A9·A10 문구 · 구조 — 웹UI `window.alert` 없음 · 레일 '+ 필터' 단추 · 필터 문구 · filter 아이콘 · 연필 단추 · 세부정보 절 순서 · 진행 `<details>` · 머리 '요청' 단추(literal), 옛 레일 문구 없음(ABSENT — `새 폴더` · `폴더로 옮기기` · `폴더에서 빼기` · `폴더 삭제` · `폴더 이름`), '에이전트 폴더' 문구 그대로, 글자색 `tc-*` 대비 4.5:1(라이트 · 다크)
  CHECK: cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

- [x] E5: A12 update 시험 고정값 — Windows `update_*` 전부 · `pe()` 고정값 회귀
  CHECK: cargo test -p coworkagent-app --test update
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 14 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 2.05s

- [x] E6: A12 바뀌면 안 되는 것 — 레일 폴더(필터) · 그룹 · 순서 · 대화 나가기 / 삭제 기존 시험(문구 · 처음 색 단정만 '이번에 바뀌는 기존 시험' 표대로)
  CHECK: cargo test -p an-core --test rail_folders && cargo test -p coworkagent-app --test rail_folders_api --test groups_api --test ux_api --test chat_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.08s

- [x] E7: A12 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E8: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

- [x] E9: A1·A2·A4·A5·A6·A7·A8·A9·A10·A11 실 화면 — 라이트 · 다크, 레일 폭 64 · 119 · 120 · 360 · 다시 열기, 에이전트 저장 성공 · 실패, 필터 만들기 · 연필 · 색 · 삭제 · 펼침, 해제 상대 삭제, 사이드바 캐릭터, 글자색, 세부정보 순서 · 진행 펼침, 북마크 / 요청 목록 이동, 제목 앞 아이콘 + 1z-25 E7 흡수(크게 · 작게 · 좁은 화면 가로 레일에서 필터 넣기 — 메뉴 · 끌어 넣기 · 빼기 · 필터 순서 끌기 · 배지 · 고름 표시 · 필터 없을 때 지금과 같음, 저장 폭이 가로 레일에 새지 않음)
  EVIDENCE: 2026-12-07 15:02 사용자(tskim) "이상 없음." — release 1.4.12(커밋 `36d447b`, `tools/rebuild_run.py` 로 띄운 설치 데이터 폴더 · 실 DB 스키마 36), Windows 11, 개정 1 ~ 4(저장 ✓ · 건물 아이콘 · 머리 목록 닫힘 · 개요 칩 '보냄' · '받음' · 라운딩 · 메모) 포함 실 화면. 항목별 기록이 아니라 일괄 확인 — 그 앞 실 화면 피드백 4건(저장 문구 · 필터 아이콘 · 머리 목록 · 개요 구분)은 개정 1 로 반영, 레일 폭 64 · 119 · 120 · 360 · 저장 실패 · 연결 상대 저장 · 가로 레일 필터 끌기는 따로 확인받은 기록 없음

- [x] E10: A13·A14·A15·A16 개정 1 — 유형 칩 글자 · 아이콘(보냄 · 받음 · 관람, logic) + literal(저장 단추 ✓ `saveQuiet` · 저장 완료 문구 없음 · 건물 아이콘 · 머리 목록 해시 이동 · 바깥 누름 닫힘 · 칩 색)
  CHECK: node --test --test-reporter=tap crates/app/web/minor.test.mjs && cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

- [x] E11: A17·A18 개정 2 · 3 — 메모 core(쓰기 · 지우기 · 4000자 · 35 → 36 업그레이드) · API(GET · PUT · 400 · 404 · 목록에 없음) + literal(둥글기 토큰 · 둥근 판 · 메모 절 맨 위 · 자동 저장)
  CHECK: cargo test -p an-core --test ui_minor --test paths && cargo test -p coworkagent-app --test ui_minor_api --test ux_literals
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s


WEAK: E9 CHECK 없음 — 수동 gate(사람이 적은 EVIDENCE 로 판정)

## 적대적 평가

- 리뷰어: Antigravity(`gemini-4-neon-high` · effort high, Orca run `run_9f61987b9ccd`, 리뷰어 작업 폴더 `C:/Users/tskim/.claude/skills` — 대상 저장소 밖), 범위 `737cbe9..<대상>`(branch · self-collect — intent · plan 커밋 뒤 구현 전부).
- 리뷰 중 Orca 가 업데이트로 다시 시작해 첫 `check --wait` 가 `runtime_unavailable`(outcome_unknown) — 다시 기다려 같은 dispatch 의 `worker_done`(outcome `succeeded`)을 받았다. 대상 작업 폴더 `git status` 리뷰 전후 같음(eval.md 미추적 1개 — 리뷰어가 만든 것 아님).

### 라운드 1/2 — 대상 `7445c05` (dispatch `ctx_2f8af8323434`)

원문 첫 줄: `요청 1z-26-eval · revision 7445c05f93ea025697e2dfb0b87242f0b341a45b · 라운드 1/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 737cbe9c7228c049cf2daccb6fe0aa198e3c64ac
Verdict: needs-attention

Backend persistence, schema 35 migration, and forget_unpaired transaction safety are solid, but web UI regressions in filter pencil-button positioning under Windows scrollbars/min-width and continuous 10s background polling of offline peers warrant fixes before shipping.

Findings:
- [medium] Filter edit pencil button collides with vertical scrollbar, resize handle, tile label, and unread badge (crates/app/web/app.css:1244-1255)
  In #app.tile-small (120px..360px), #rail has padding-left: 16px (--sp-4) and overflow-y: auto, so .rail-folder-head starts at x=16px inside #rail. Line 1253 places .folder-edit (20px wide) at left: calc(var(--rail-w) - var(--sp-4) - 24px), putting it at x = rail_w - 24px .. rail_w - 4px inside #rail. This overlaps the trailing 8px of .tile-name (which runs from x=48px to x = rail_w - 16px, line 891), sits 1px from #rail_resize (left: calc(var(--rail-w) - 3px), z-index: 5), and—when #rail scrolls vertically on Windows where classic scrollbars take ~17px (inference: browser/OS-dependent scrollbar width)—is mostly covered or clipped by the scrollbar. In normal mode (64px..119px), .folder-edit (top: -8px; right: -12px, line 1245) sits directly over .rail-badge (top: -6px; right: -6px, line 318), obscuring collapsed-filter unread counts on hover, and at the 64px minimum width its right edge hits x=64px right under #rail_resize (x=61..67px). This directly affects the untested E9 rail widths (64/120/360) and filter edit interaction.
  Recommendation: In #app.tile-small, lay out .rail-folder-head as a full-width flex row inside #rail (with right padding clearing #rail_resize) so .tile-name truncates cleanly before .folder-edit and automatically shrinks when a vertical scrollbar appears; in normal mode, place .folder-edit on a non-overlapping corner (or reserve clearance from .rail-badge and #rail_resize at 64px).
- [medium] Sidebar rendering polls /api/peers/{id}/agents every 10s for every offline paired peer (crates/app/web/js/sidebar.js:128-132)
  renderConvList() (line 191) and renderStarred() (line 244) now call wantPeerIcons(rows) (lines 128-132), invoking loadPeerAgents(id) for every paired peer with an outgoing conversation whenever peerAgentsDue() is true. Because app.js runs setInterval(() => refresh(), 5000) -> loadConvs() -> renderConvList(), and peerAgentsDue() retries failed lookups (names === null) every PEER_AGENTS_RETRY_MS (10_000 ms), every offline paired peer with any outgoing conversation now triggers a live outbound connection attempt (GET /api/peers/{id}/agents -> 502) every 10 seconds across all views when the '나' rail tile is active—not just when a conversation with that peer is open. Stage 4's headless check already logged 5 502 errors for a single offline peer; with multiple offline peers this causes continuous network/timeout churn and browser console error spam.
  Recommendation: Skip background wantPeerIcons() retries for peers whose presence(p).key === 'offline' (retrying once presence updates or when the user opens a conversation/agents view for that peer), or apply exponential backoff / a much longer retry interval for background sidebar icon hydration.
- [low] forgetPeer omits loadGroups() and loadCounts(), leaving stale group membership and request/activity badges (crates/app/web/js/home.js:24-36)
  After POST /api/peers/{id}/forget succeeds, forgetPeer() (lines 24-36) only calls loadConvs() and refreshHome(), unlike convEndForm() in crates/app/web/js/conv-menu.js (lines 169-177) which reloads groups (loadGroups()) and runs refresh(). Because state.groups and loadCounts() are not refreshed immediately, g.convs retains deleted conversation IDs and sidebar request/activity counts (state.reqWaiting, state.waitingBy, state.unseen, #bell_dot) still include the forgotten peer's deleted waiting requests and unseen activity until the next 5-second poll.
  Recommendation: Call await loadGroups() and await loadCounts() (or pass refresh as act()'s post-callback, matching convEndForm) after POST /api/peers/{id}/forget.
- [low] saveRailWidth lacks request serialization and error rollback (crates/app/web/js/rail.js:443-452)
  saveRailWidth(w) (lines 443-452) optimistically mutates DOM and state.settings, then sends an unserialized PUT /api/settings request. Rapid ArrowLeft/ArrowRight presses on #rail_resize (lines 488-493) or back-to-back drags can issue concurrent PUT requests that commit out of order on the server, persisting an earlier width. In addition, if PUT fails, state.settings.ui_rail_width, --rail-w-user, and #ui_tile_size remain at the unsaved value (causing even a subsequent cancelled drag to restore the unsaved width from line 462), unlike prefs.js which reverts to server state on failure.
  Recommendation: Wrap saveRailWidth persistence in SendLatest (matching homeZoomSaver and foldSaver) and revert ui_tile_size/ui_rail_width from GET /api/settings (or prior values) on failure.

Next steps:
- Fix .folder-edit layout in crates/app/web/app.css and verify E9 manually at widths 64/119/120/360 with a scrollable rail on Windows in both light and dark themes.
- Gate or back off background wantPeerIcons() retries in crates/app/web/js/sidebar.js for offline paired peers.
- Refresh groups and counts in forgetPeer() (crates/app/web/js/home.js) and serialize/rollback saveRailWidth() (crates/app/web/js/rail.js).
```

판단 · 조치:

| # | 지적 | 판단 | 조치 |
|---|---|---|---|
| R1-1 | [medium] 필터 연필이 세로 스크롤바 · 폭 손잡이 · 이름 끝 · 안 읽음 배지와 겹침 | 사실(배지 · 손잡이 쪽 — 크게 모양 배지 자리 `top -6 · right -6` 과 연필 `top -8 · right -12` 가 같은 모서리, 작게 모양은 `--rail-w` 따라 오른쪽 끝) | 연필을 두 모양 모두 필터 아이콘 왼쪽 위(`top -8px · left -8px`)로 — 배지(오른쪽 위) · 손잡이 · 스크롤바(오른쪽 끝)와 떨어짐, 작게 모양 `--rail-w` 계산 규칙 지움. 관측: 72px 연필 x 7.5 · 손잡이 x 69, 200px 연필 x 8 · 손잡이 x 197(스크린샷) |
| R1-2 | [medium] 사이드바가 꺼진 상대의 에이전트 목록을 10초마다 물음 | 사실(자동 점검 콘솔 502 5건) | `wantPeerIcons` — 한 번 물은 뒤로는 방금 통신한(`presence` online · focus) 상대만 배경으로 다시 묻는다(대화를 열면 대화 화면이 기존 간격으로 묻는다). 관측: 꺼진 상대 1 · 개요 35초에 요청 1건. literal 1 |
| R1-3 | [low] 해제 상대 삭제 뒤 그룹 · 수 다시 읽지 않음 | 사실 | `forgetPeer` — `loadGroups` 뒤 `act(…, refresh)`(대화 나가기와 같음). 성공 문구 조사 "와(과)의". literal 1 |
| R1-4 | [low] 레일 폭 저장이 겹쳐 보내지고 실패해도 되돌리지 않음 | 사실 | `railWidthSaver = new SendLatest(…)`(한 번에 하나 · 마지막 값만), 실패면 상태 줄 + `GET /api/settings` 값으로 크기 · 폭 되돌림. literal 2(바뀐 저장 꼴 1 포함) |

검증(수정 뒤): 워크스페이스 시험 실패 0 · clippy 0 · 웹 `# fail 0` · `check_code_tidy` · `check_crates` PASS · Edge headless 자동 점검 다시(해당 항목 PASS).

### 라운드 2/2 — 대상 `58e27a6` (dispatch `ctx_8b9cf8a165cf`)

원문 첫 줄: `요청 1z-26-eval · revision 58e27a6ed1bb7b59b7729d1d44e55852a7ac4322 · 라운드 2/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 737cbe9c7228c049cf2daccb6fe0aa198e3c64ac
Verdict: needs-attention

No-ship: Rust backend (forget_unpaired, schema 35 migration, settings/patch validation) and R1-2/R1-3 fixes hold up, but the R1-1 pencil repositioning in 58e27a6 causes .folder-edit to cover 25% of the filter icon in default tile-small mode and intercept clicks/drags/drops while invisible, and R1-4's railWidthSaver error rollback can clobber a newer queued width that subsequently succeeds.

Findings:
- [medium] .folder-edit covers 25% of the filter icon in default tile-small mode and intercepts toggle/drag/drop events while hidden (crates/app/web/app.css:1244-1247)
  Commit 58e27a6 moved .folder-edit (20x20px) to position: absolute; top: -8px; left: -8px; for both tile sizes without pointer-events: none when hidden (opacity: 0). In the default tile-small layout (index.html:11, #app.tile-small .rail-btn is 24x24px at app.css:889), .folder-edit is rendered after .rail-btn.folder inside .rail-folder-head (rail.js:169) and occupies (-8..12, -8..12), directly occluding the upper-left 12x12px quadrant (25% of the filter button area) and obscuring the funnel icon. Because .folder-edit remains pointer-interactive even at opacity: 0, clicking or tapping the upper-left quarter of the filter icon (or the 8px margin above/left of it) opens the edit dialog instead of toggling expand/collapse or initiating a filter reorder drag (tileGrab on .rail-btn.folder). Furthermore, dragging a peer or group tile onto that upper-left quadrant fails to drop into the filter because drag.js:195 calls document.elementFromPoint(e.clientX, e.clientY)?.closest?.('[data-drag="rail_folder"]'), which hits the sibling .folder-edit button and resolves to null.
  Recommendation: Set pointer-events: none on .folder-edit by default and enable pointer-events: auto only under .rail-folder-head:hover .folder-edit, .rail-folder-head:focus-within .folder-edit (and disable pointer-events while railDragging, or match .rail-folder-head in drag.js:195). In #app.tile-small, place .folder-edit outside the 24x24 icon bounds (for example as a trailing flex item in a full-width .rail-folder-head row next to a flex: 1; min-width: 0 label) so it neither covers the filter icon nor collides with #rail_resize or scrollbars.
- [low] railWidthSaver error rollback can overwrite a newer queued width that subsequently succeeds (crates/app/web/js/rail.js:445-469)
  saveRailWidth(w) (rail.js:462-469) optimistically applies width w to the DOM and state.settings before pushing w into railWidthSaver (SendLatest). If an in-flight PUT /api/settings for an earlier width fails while a newer width is already queued (railWidthSaver.waiting === true), the catch block (rail.js:448-459) unconditionally fetches GET /api/settings and reverts applyTileSize, applyRailWidth, #ui_tile_size, and state.settings to the old server value. SendLatest then drains and sends the queued newer width; when that second PUT succeeds, the try branch (rail.js:446-447) does not re-apply it. As a result, the server persists the newer width while the visible rail, --rail-w-user, #ui_tile_size, and state.settings remain stuck at the stale server width until reload.
  Recommendation: Skip the GET /api/settings rollback in railWidthSaver's catch block whenever railWidthSaver.waiting is true (checking both before and after await api('GET', '/api/settings')), and re-apply w to DOM and state.settings in the success branch when !railWidthSaver.waiting.

Next steps:
- Add pointer-events gating to .folder-edit, reposition it outside the 24x24 filter icon in #app.tile-small, and handle .rail-folder-head hit-testing in drag.js:195.
- Guard railWidthSaver error rollback against queued writes in crates/app/web/js/rail.js.
- Complete manual E9 verification across light/dark themes, widths 64/119/120/360, and drag-into-filter on Windows.
```

판단 · 조치:

| # | 지적 | 판단 | 조치 |
|---|---|---|---|
| R2-1 | [medium] R1-1 로 옮긴 연필이 작게 모양 24px 아이콘의 왼쪽 위 1/4 을 덮고, 숨은 채로 누름 · 끌어 넣기를 가로챔 | 사실 | 연필은 보일 때(`:hover` · `:focus-within`)만 `pointer-events: auto`, 작게 모양은 16px 로 아이콘 바깥 왼쪽(`left -16px` — 레일 안쪽 여백)에. 끌어 넣기는 `.rail-folder-head`(연필 포함) 위도 그 필터로(`drag.js`). 관측: 상대 타일을 필터 왼쪽 위 모서리(+4,+4)에 놓기 → 넣어짐 |
| R2-2 | [low] 레일 폭 저장 실패 되돌리기가 줄에 있던 새 폭을 덮음 | 사실 | 실패 때 다음 값이 줄에 있으면(`railWidthSaver.waiting`) 되돌리지 않음 — 다시 읽기 전 · 뒤 두 번 확인 |

라운드 상한(2/2) — 이 수정 뒤 재리뷰 없이 종료(사용자 전역 규칙). 검증(수정 뒤): 워크스페이스 시험 실패 0 · clippy 0 · 웹 `# pass 207` `# fail 0` · `check_code_tidy` · `check_crates` PASS · Edge headless 자동 점검 다시(해당 항목 PASS — FAIL 2 는 점검 스크립트 쪽: 받은 대화는 사이드바가 아니라 '에이전트 응답' 목록에 있음(따로 확인 `peer-2`), 502 는 페이지 열 때마다 꺼진 상대 1회).

## 미조치 지적

없음

## 평가 메모

- 라운드 1 · 2 지적 6건 모두 반영(재리뷰 없이 상한 도달, 라운드 2 수정분과 개정 1 ~ 4 는 리뷰어가 보지 않았다).

- gate 문구와 측정의 어긋남(판정에는 영향 없음): E1 문구의 "페어링 상대 거절" 은 E2(`ui_minor_api` `forget_unpaired_peer`)가 잰다 · E4 문구의 "세부정보 절 순서" 는 E3(`minor.test.mjs`)이 잰다 · E6 "이번에 바뀌는 기존 시험" 표 밖에서도 바뀐 시험 — `paths.rs` `icon_color_white` · `ux_api.rs` 즐겨찾기 응답(`title_color` null) · `conv_clear.rs` · `view.test.mjs`(레일 폭 CSS · `agentSaveFailText` 단정) · `css_tokens` 예외 `--rail-w-user` · `ux_literals` `convItem` literal 4(stage 2 · 3 "plan 과 다른 점").
- 리뷰어 작업 폴더 `C:/Users/tskim/.claude/skills`(대상 저장소 밖 Orca worktree) — 리뷰 뒤 `git -C … status` 에 `graphify/` 변경 9 · `SKILL.md.bak` 이 있다. 리뷰 전 상태를 기록하지 않아 리뷰어가 만든 것인지 가릴 수 없다(파일 이름 · 내용이 graphify 갱신이라 리뷰와 무관해 보인다 — 추정). 대상 작업 폴더는 리뷰 전후 같음.
- 라운드 2 수정분(`95b30bb`)은 리뷰어가 보지 않았다(상한 2/2). 작게 모양(200px) 자동 점검: 연필 x 0 ~ 16 · 아이콘 x 16 ~ 40(겹침 없음) · 아이콘 왼쪽 위 누름 = 펼침 / 접힘 · 연필 누름 = 상자 · 아이콘 왼쪽 위에 놓기 = 넣기.
- 에이전트 저장 실패 문구는 화면에서 보지 못했다(성공만 — 실패는 `act` 의 "… 실패: {사유}" 경로) — E9.
