# eval.md — 1z-25.rail-folder 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: c052f56bceaac02f4a837c72fc899d392b0f2b9a

- [x] E1: A1·A6 저장 — 스키마 34 · 폴더 만들기 · 이름 규칙(0 · 1 · 40 · 41자, 같은 이름) · 이름 바꾸기 · 삭제(소속 지움) · 한 타일 한 폴더 · 상대 · 그룹 삭제 시 소속만 지움 · 업그레이드에 기존 행 그대로
  CHECK: cargo test -p an-core --test rail_folders
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.58s

- [x] E2: A1·A2·A4 API — 만들기 · 이름 바꾸기 · 삭제 · 펼침 저장 · 넣기 · 빼기 · '나' · 없는 타일 · 없는 폴더 거절 · PUT /api/order rail_folder
  CHECK: cargo test -p coworkagent-app --test rail_folders_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s

- [x] E3: A3·A4·A5 화면 로직 — 폴더 소속으로 나누기(폴더 안 상대 먼저 · 그룹 뒤 · 레일 순서) · 원래 묶음에서 빠짐 · 배지 합 · 접힌 폴더 고름 표시 · 빈 폴더
  CHECK: node --test --test-reporter=tap crates/app/web/view.test.mjs
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

- [x] E4: A2·A4 끌기 · 한 칸 옮기기 — 폴더 안 타일 data-section 으로 같은 종류끼리만, 폴더 위 놓기 = 넣기(문구 · literal)
  CHECK: cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.25s

- [x] E5: A3 펼침 기억 — 다시 그려도 · 다시 열어도 펼침 그대로(API 왕복)
  CHECK: cargo test -p coworkagent-app --test rail_folders_api open_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.25s

- [x] E6: A7 바뀌면 안 되는 것 — 그룹 · 순서 · 레일 기존 시험 그대로
  CHECK: cargo test -p coworkagent-app --test groups_api --test ux_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.61s

- [ ] E7: A1·A2·A3·A4·A5·A7 실 화면 — 크게 · 작게 · 가로 레일(좁은 화면) · 라이트 · 다크에서 만들기 · 넣기(메뉴 · 끌기) · 빼기 · 펼침 · 배지 · 고름 표시 · 폴더 순서 끌기, 폴더 없을 때 지금과 같음
  EVIDENCE: pending

- [ ] E8: 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: FAIL(rc=101) test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E9: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

ABANDON: E7 실 화면(크게 · 작게 · 가로 레일 · 라이트 · 다크, 라운드 2 수정분) 사용자 미확인 — 사용자 결정 2026-12-07("먼저 종결" — 레일 폴더를 '필터' 로 바꾸는 후속 Task 1z-26 의 실 화면 확인으로 넘김)
ABANDON: E8 워크스페이스 시험 중 `update` 3건(`update_applies_newer` · `update_rollback_and_settled` · `update_skips_rolled_back_tag`) 실패 — 1z-25 밖 원인: main `68d1c79`(macOS 자동 업데이트)가 시험 `pe()` 의 `b"PE\0\0"`(NUL 바이트)를 `b"PE  "`(공백)으로 바꿈(Windows 만). 제품 코드 정상(`real_signed_release` 통과). 사용자 결정 2026-12-07 — 수정은 1z-26 범위, 나머지 시험은 통과

## 적대적 평가

- 리뷰어: Antigravity(`gemini-4-neon-high` · effort high, Orca run `run_ed880e070964`), 범위 `8b615f8..<대상>`(branch · self-collect — 1z-24 종결 문서는 대상 밖).

### 라운드 1/2 — 대상 `c48aaad` (dispatch `ctx_09aa4a274344`)

원문 첫 줄: `요청 1z-25-eval · revision c48aaad31702e18d14f1f1cb645699e48354c250 · 라운드 1/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 8b615f8
Verdict: needs-attention

No-ship: optimistic folder toggle has unprotected refresh/double-click races, narrow-screen (<=720px) folder CSS breaks horizontal rail layout and drag reordering, menu folder moves silently report success on API failure and drop keyboard focus, and non-transactional peer deletion can leave orphan memberships.

Findings:
- [high] toggleFolder optimistic open state loses races against 5s refresh and rapid double-clicks (crates/app/web/js/rail.js:173-197)
  1) What can go wrong: Clicking a folder tile to collapse/expand can snap back to the old state, persist the wrong open flag in SQLite on rapid double-clicks, or fail to roll back on API error. 2) Why vulnerable: toggleFolder (rail.js:185-197) mutates f.open optimistically and fires an unserialized PATCH /api/rail-folders/{id}. Meanwhile loadFolders (rail.js:173-182), triggered every 5s by app.js:84 and on peer/group SSE events by events.js:32, replaces state.railFolders wholesale and only preserves order via keepOrder—not open state. A GET started before the click overwrites f.open with the stale server value; two rapid clicks send concurrent PATCHes that can commit out of order on the server; and catch mutates the closure-captured f.open = !f.open, which either mutates a detached object if loadFolders ran or corrupts live state if a later toggle succeeded. 3) Impact: User-visible folder flicker/reversion and UI-vs-DB divergence violating A3. 4) Concrete fix: Serialize per-folder open updates with SendLatest (like orderSave in drag.js:47-65), track pending/stamped open overrides applied inside loadFolders, and reconcile via loadFolders on error instead of flipping a captured object reference.
  Recommendation: Use SendLatest + per-folder stamp/override state for toggleFolder, apply pending open overrides in loadFolders, and reload from server on PATCH error instead of flipping f.open on a possibly detached object.
- [high] Narrow-screen (<=720px) horizontal rail breaks folder layout and pointer-drag reordering (crates/app/web/app.css:1205-1215)
  1) What can go wrong: At viewport width <=720px, folders stack vertically inside the horizontal top rail, tile names collide with adjacent tiles, and pointer-drag reordering of folders and in-folder tiles is completely stuck at index 0. 2) Why vulnerable: app.css:702-703 switches #rail and #rail_pcs to flex-direction: row under @media (max-width: 720px), but .rail-folders, .rail-folder, and .rail-folder-body (app.css:1205-1212) have no horizontal override and remain flex-direction: column. In addition, the #app.tile-small folder rules (app.css:1214-1215) are placed outside @media (min-width: 721px) (unlike existing tile-small rules at app.css:854-864); since index.html:11 sets class="tile-small" by default, narrow viewports keep 40px tiles with bottom-positioned .tile-name labels while shrinking gap from --sp-6 to --sp-3 and stripping .rail-folder-body background/padding. Because drag.js:175,206,208 computes across = true (#rail is row) and projects centers onto the X axis, vertically stacked folders/in-folder tiles share identical X centers, so railSlot (logic/rail.js:39-44) always returns index 0. 3) Impact: Visual overlap and broken drag reordering on narrow screens (directly blocking plan.md risk item and E7). 4) Concrete fix: Move app.css:1214-1215 inside @media (min-width: 721px) and add flex-direction: row layout rules for .rail-folders, .rail-folder, and .rail-folder-body inside @media (max-width: 720px).
  Recommendation: Scope the #app.tile-small folder rules (lines 1214-1215) inside @media (min-width: 721px) and add @media (max-width: 720px) rules setting .rail-folders, .rail-folder, and .rail-folder-body to flex-direction: row.
- [medium] placeInFolder swallows errors so menu actions display fake success messages on failure (crates/app/web/js/rail.js:200-207)
  1) What can go wrong: When PUT /api/rail-folders/items fails (e.g. 400 stale folder/tile id, 502 DB error, or network error), the UI immediately overwrites the failure message with a success confirmation. 2) Why vulnerable: Unlike changeGroup (rail.js:388-398) which returns a boolean ok flag, placeInFolder (rail.js:200-207) catches errors, writes to #status_msg, calls loadFolders(), and returns undefined. Its callers in folders.js:140-141 ('폴더 X 에 넣었습니다'), folders.js:158-159 ('폴더에서 뺐습니다'), and folders.js:38-41 via line 147 ('새 폴더 …' -> '폴더 X 을 만들었습니다', also triggering a duplicate loadFolders()) unconditionally overwrite #status_msg after awaiting placeInFolder. 3) Impact: Silent failure where users are told a tile was moved/removed even though the server rejected the change. 4) Concrete fix: Return a boolean ok from placeInFolder (matching changeGroup), gate success status text in folders.js on ok === true, and avoid calling loadFolders() twice in nameForm when after already reloads.
  Recommendation: Return true/false from placeInFolder like changeGroup and only write success text in folders.js:38-41, 140-141, and 158-159 when it returns true.
- [medium] Tile folder menu drops keyboard focus on move/remove and submenu lacks keyboard back and viewport clamping (crates/app/web/js/folders.js:131-163)
  1) What can go wrong: Moving a tile into or out of a folder via the tile menu drops keyboard focus to document.body, and opening '폴더로 옮기기 ▸' traps keyboard navigation with no ArrowRight/ArrowLeft back path and no bottom-edge viewport repositioning. 2) Why vulnerable: folders.js:139-141 and 157-159 call closeFloat(false) before awaiting placeInFolder(); because closeFloat(false) empties #float without focusing anything, activeElement becomes document.body, keepFocus (drag.js:18) skips focus restoration on renderRail(), and focusAfterFloat is never called (unlike folders.js:40,80 and tiles.js:263). In folders.js:134-152, the '폴더로 옮기기 ▸' item omits aria-haspopup="menu", lacks ArrowRight/ArrowLeft submenu handling (unlike conv-menu.js:76-97), and replaces #float contents without clamping #float top against window.innerHeight - 8 (unlike conv-menu.js:72-73). 3) Impact: Keyboard-only users lose rail focus after every menu move/remove and cannot navigate back from the submenu or see items that overflow below the viewport. 4) Concrete fix: Call focusAfterFloat after placeInFolder targeting the moved tile (or target folder if collapsed), and align '폴더로 옮기기 ▸' with conv-menu.js submenu ARIA, ArrowRight/ArrowLeft navigation, and viewport clamping.
  Recommendation: Restore focus via focusAfterFloat after placeInFolder in folders.js:140 and 158, and add aria-haspopup="menu", ArrowRight/ArrowLeft handling, and viewport-bottom clamping when swapping #float to the folder target list.
- [medium] Non-transactional peers::remove / remove_spki can leave orphan rail_folder_items rows reused by future peers (crates/core/src/peers.rs:136-163)
  1) What can go wrong: Deleting a peer concurrently with a folder placement can leave an orphan row in rail_folder_items that is later silently inherited by a newly added peer. 2) Why vulnerable: peers::remove (peers.rs:136-140) and peers::remove_spki (peers.rs:157-163) execute rail_folders::forget and DELETE FROM peers as separate autocommit statements on Node's SQLite connection (node.rs:633,872), whereas groups::remove (groups.rs:152-159) wraps them in write_tx. Because rail_folders_api::place runs rail_folders::put on Chat's separate SQLite connection (rail_folders_api.rs:137), a put executing between forget and DELETE FROM peers still finds the peer in peers (rail_folders.rs:91) and commits a rail_folder_items row right before peers deletes the row. Since peers.id is INTEGER PRIMARY KEY without AUTOINCREMENT (db.rs:37), SQLite can reuse that exact id for the next added peer, silently placing the new peer into the old folder. Additionally, deleting a peer in settings/conn.js:98,139-143 or a group in tiles.js:261 does not call loadFolders(), leaving stale items in state.railFolders until the next 5s refresh. 3) Impact: Violation of A6 (no orphan membership on peer deletion) and unexpected folder assignment of newly paired peers (inference for exact race window, verified structurally from separate connections and missing write_tx). 4) Concrete fix: Wrap peers::remove and peers::remove_spki in crate::db::write_tx(conn)? (matching groups::remove) and call loadFolders() alongside loadPeers/loadGroups in peer/group delete UI paths.
  Recommendation: Wrap peers::remove and peers::remove_spki in crate::db::write_tx(conn)? so share::forget_peer, rail_folders::forget, and DELETE FROM peers commit atomically, and refresh loadFolders() after peer/group deletion in the UI.

Next steps:
- Serialize toggleFolder with SendLatest + per-folder pending open state applied in loadFolders, and add a unit/API-race test verifying stale GET responses do not revert an in-flight toggle.
- Fix app.css narrow-screen (<=720px) horizontal rail folder layout and move #app.tile-small folder rules inside @media (min-width: 721px), then verify drag reordering at <=720px in E7.
- Return boolean ok from placeInFolder, gate success status messages in folders.js, and restore keyboard focus with focusAfterFloat plus submenu keyboard/viewport handling.
- Wrap peers::remove and peers::remove_spki in db::write_tx and refresh loadFolders() after peer/group deletion.
```

판단 · 조치:

| # | 지적 | 판단 | 조치 |
|---|---|---|---|
| R1-1 | [high] 펼침 낙관 갱신이 5초 새로 고침 · 빠른 두 번 누름과 경쟁 | 사실 | 저장 중 바람(`openWanted`)을 받은 목록에 덮어 씌움 · 폴더별 저장 줄(마지막 값만), 실패면 서버 값 다시 읽기. 관측: 두 번 누름 → 처음 상태 · 누른 뒤 새로 고침 · 다시 열기에도 유지. literal 2 |
| R1-2 | [high] 좁은 화면(가로 레일)에서 폴더가 세로로 · 작게 규칙이 미디어 밖 | 사실 | 작게 규칙을 `@media (min-width: 721px)` 안으로, `max-width: 720px` 에서 폴더 묶음 · 폴더 · 안 타일 가로. 관측: 700px 가로 레일 스크린샷. literal 1 |
| R1-3 | [medium] 넣기 · 빼기 실패에도 성공 문구 | 사실 | `placeInFolder` 가 참 / 거짓을 돌려주고 성공일 때만 문구. literal 1 |
| R1-4 | [medium] 메뉴로 넣고 뺀 뒤 초점 잃음 · 하위 메뉴 aria · 화면 맞춤 | 사실 | 넣기 · 빼기 뒤 그 타일로 초점, 하위 메뉴는 `openFloat` 로 다시 열어 위치 맞춤 · `aria-haspopup="menu"`. ←/→ 키 이동은 두지 않음(기존 메뉴들과 같음). 관측: Shift+F10 → 하위 메뉴 → 넣기 뒤 초점 = 폴더 안 그 타일 |
| R1-5 | [medium] 상대 삭제가 트랜잭션이 아니어서 다른 연결의 넣기가 끼면 소속이 남음 | 사실 | `peers::remove` · `remove_spki` 를 한 트랜잭션으로. 그룹 삭제 뒤 폴더 목록 다시 읽기. 동시성 시험은 두지 않음(두 연결 경쟁 재현이 비결정적) |

### 라운드 2/2 — 대상 `874d5ba` (dispatch `ctx_ccdb291400cb`)

원문 첫 줄: `요청 1z-25-eval · revision 874d5ba2ae56c7b1b6c8ec54be6b189c846d17e9 · 라운드 2/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 8b615f8 (874d5ba)
Verdict: needs-attention

No-ship: R1 fixes resolved R1-2/R1-3/R1-5 core paths, but the R1-1 folder-toggle race fix still allows a pre-click GET to revert open state after PATCH completes (and drops queued toggles on transient error), default tile-small indented folder tiles mathematically overflow #rail horizontally, dragging an in-folder tile onto its own folder header cancels reordering into a no-op PUT, and moving a tile into a collapsed folder still falls back to #rail_me.

Findings:
- [medium] R1-1 toggleFolder fix still loses stale-GET races after PATCH finishes and drops queued clicks on error (crates/app/web/js/rail.js:173-214)
  1) What can go wrong: A folder toggle can snap back to its pre-click open/closed state right after PATCH succeeds (desyncing UI from SQLite until the next refresh), and a transient PATCH failure during rapid multi-clicks silently drops the user's latest queued toggle. 2) Why vulnerable: Unlike keepOrder/orderStamp on rail.js:179-181, loadFolders (rail.js:178-188) takes no pre-GET stamp for openWanted. When a GET /api/rail-folders started by the 5s refresh (app.js:84) or any peer/group/conv SSE event (events.js:32, sync.js:50) resolves after toggleFolder's PATCH finishes and runs openWanted.delete(id) (rail.js:203), openWanted.has(f.id) is false at line 182 so the stale GET overwrites state.railFolders with the old open value. Additionally, on PATCH error, catch (rail.js:204-208) calls openWanted.delete(id) unconditionally even if newer clicks changed openWanted, causing subsequent queued openChain steps to see sending === undefined (line 200) and no-op after loadFolders reverts state. 3) Impact: Violates A3 open-state persistence consistency under active SSE/refresh traffic and leaves R1-1 partially unfixed (ux_literals.rs:623-624 only asserts literal strings). 4) Concrete fix: Track a monotonic per-folder openStamp (incremented on toggle and PATCH completion, matching orderStamp/orderToApply in drag.js:49-79) captured before GET in loadFolders so stale GETs apply the last committed/wanted open state, and in catch only delete openWanted when openWanted.get(id) === sending.
  Recommendation: Add a per-folder monotonic openStamp captured before api('GET', '/api/rail-folders') in loadFolders (mirroring orderStamp/orderToApply) to keep the latest open state against stale GETs, and guard openWanted.delete(id) in catch with openWanted.get(id) === sending.
- [medium] Indented folder tiles overflow #rail horizontally in default tile-small mode (crates/app/web/app.css:1214-1217)
  1) What can go wrong: Whenever any folder containing at least one tile is expanded in the default tile-small mode (index.html:11, viewport >=721px), #rail overflows horizontally, causing a horizontal scrollbar or clipping the right edge of indented tile names. 2) Why vulnerable: #rail has border-box width 168px (--rail-w-small, app.css:131,248,855), border-right: 1px, and overflow-y: auto (app.css:304, which computes overflow-x to auto), leaving 167px inner width (or ~152px when a vertical scrollbar appears). Inside .rail-folder-body, padding-left: var(--sp-4) (16px, app.css:1216) stacks onto #rail padding-left: 16px (app.css:856), a 24px .rail-btn (app.css:858), and 8px --sp-2 label offset (app.css:860), starting .tile-name at x=64px. Because .tile-name keeps width: calc(var(--rail-w-small) - 64px) = 104px without subtracting the folder indent, its right edge lands at 64 + 104 = 168px > 167px. 3) Impact: Deterministic layout overflow/horizontal scrollbar in the default rail mode on E7 visual verification. 4) Concrete fix: Inside @media (min-width: 721px) at app.css:1214-1217, narrow indented labels with #app.tile-small .rail-folder-body .rail-btn .tile-name { width: calc(var(--rail-w-small) - 64px - var(--sp-4)); }.
  Recommendation: Add '#app.tile-small .rail-folder-body .rail-btn .tile-name { width: calc(var(--rail-w-small) - 64px - var(--sp-4)); }' inside the @media (min-width: 721px) block in app.css:1214-1217.
- [low] Dragging an in-folder tile onto its own folder header cancels reordering and sends a no-op PUT (crates/app/web/js/drag.js:195-200)
  1) What can go wrong: Dragging a peer or group tile upward inside an open folder to move it before the first item fails to reorder if the pointer slightly enters its own folder tile, showing .drop-into on its current folder and issuing a redundant PUT /api/rail-folders/items + GET /api/rail-folders no-op. 2) Why vulnerable: tileGrab (drag.js:195-200) matches any [data-drag='rail_folder'] under the pointer and returns early before railSlot without checking whether the hovered folder is already the dragged tile's own section (d.section). In default tile-small mode, the first tile inside a folder is 24px tall and only 12px (--sp-3) below its folder header, so dragging to index 0 frequently touches the parent folder tile. 3) Impact: Broken/flaky drag-to-top reordering inside open folders (A4) and unnecessary network round-trips. 4) Concrete fix: Import railSection from ./logic/rail.js and change drag.js:196 to check 'if (folder && railSection(Number(folder.dataset.id)) !== d.section)' so hovering a tile's own folder header falls through to railSlot.
  Recommendation: Exclude the dragged tile's own folder in drag.js:196 using railSection(Number(folder.dataset.id)) !== d.section so overshooting upward falls through to railSlot.
- [low] Moving a tile into a collapsed folder falls back to #rail_me, and detached anchors misposition submenus (crates/app/web/js/folders.js:131-156)
  1) What can go wrong: Moving a tile via tile menu into a collapsed folder jumps keyboard focus to #rail_me instead of the target folder tile; additionally, if the 5s refresh or an SSE event re-renders #rail while a tile/folder menu is open, opening '폴더로 옮기기 ▸' (or '새 폴더 …' / '이름 바꾸기') repositions the float to the top-left corner (8px, 8px). 2) Why vulnerable: folders.js:144 calls focusAfterFloat(tileSel(t)), but folderBlock (rail.js:157-159) omits inner tiles when f.open is false, so document.querySelector(tileSel(t)) returns null and focusAfterFloat (float.js:34-36) falls back to #rail_me (R1-4 only verified moving into an open folder). Meanwhile, folders.js:92,139,150 pass the captured anchor element to openFloat without checking anchor.isConnected; after drawRailTiles calls replaceChildren (rail.js:166-169), anchor.getBoundingClientRect() returns all zeros. 3) Impact: Keyboard focus jumps to the top of the rail on collapsed-folder moves and submenus can jump to (8px, 8px) during background refreshes. 4) Concrete fix: After placeInFolder into f.id, fall back to `#rail_folders [data-drag="rail_folder"][data-id="${f.id}"]` when tileSel(t) is absent, and re-query the live rail element if !anchor.isConnected before calling openFloat.
  Recommendation: In folders.js:144, fall back focus to the target folder tile when tileSel(t) is not in DOM (collapsed folder), and re-resolve detached anchors before calling openFloat in submenu/form transitions.

Next steps:
- Add a per-folder monotonic openStamp in rail.js (like orderStamp/orderToApply) so stale GET /api/rail-folders responses cannot revert a completed toggleFolder PATCH, and guard openWanted.delete(id) on error when newer clicks are queued.
- Fix #app.tile-small .rail-folder-body .rail-btn .tile-name width in app.css:1214-1217 and verify zero horizontal overflow during E7 manual/visual inspection.
- Guard drag.js:196 against dropping a tile onto its own folder header, and fall back collapsed-folder move focus to the target folder tile (plus live anchor lookup) in folders.js.
```

판단 · 조치(라운드 상한 — 수정 뒤 재리뷰 없음, 커밋 `3efba78`):

| # | 지적 | 판단 | 조치 |
|---|---|---|---|
| R2-1 | [medium] R1-1 수정 뒤에도 PATCH 가 끝난 뒤 도착한 옛 GET 이 펼침을 되돌림 · 실패가 새 바람까지 지움 | 사실 | 폴더별 누름 횟수(`openTicks`) — 읽기 시작 뒤 눌렸으면 받은 값 대신 화면 값, 실패는 보낸 값이 지금 바람일 때만 지움. literal |
| R2-2 | [medium] 작게 모드 들여쓴 타일 이름이 레일 폭을 넘음 | 사실(폭 계산 — 브라우저 측정 없음) | 폴더 안 이름 폭에서 들여쓰기만큼 뺌. literal |
| R2-3 | [low] 폴더 안 타일을 위로 끌다 자기 폴더 머리에 닿으면 자리 옮기기가 넣기(헛 PUT)로 | 사실 | 자기 폴더 머리는 넣기 대상에서 뺌. literal |
| R2-4 | [low] 접힌 폴더에 넣은 뒤 초점이 '나' 로 · 다시 그려져 떨어진 메뉴 기준 요소로 상자가 왼쪽 위로 | 사실 | 타일이 안 보이면 그 폴더 타일로 초점, 메뉴 기준은 같은 타일 · 폴더의 새 요소. literal |

## 비교 리뷰 — Codex(사용자 요청 2026-12-04 "codex 와 antigravity 의 코드리뷰 품질을 비교")

같은 요청문(리뷰어 이름 · 요청 식별자만 다름 — `diff` 확인) · 같은 대상(`c48aaad` · `874d5ba`) · `gpt-6.1-sol` effort high, run `run_5765644b5149`. 라운드 상한에 세지 않는다. 두 리뷰어 모두 리뷰어 작업 폴더 · 대상 작업 폴더를 바꾸지 않았다(`git status` 깨끗).
라운드 2 요청문에는 Antigravity 라운드 1 결과(이 문서)가 들어 있어 Codex 라운드 2 도 그것을 보고 시작했다.

### Codex 라운드 1 — 대상 `c48aaad` (dispatch `ctx_add00b206548`)

원문 첫 줄: `요청 1z-25-eval-codex · revision c48aaad31702e18d14f1f1cb645699e48354c250 · 라운드 1/2`

```text
# Codex Adversarial Review

Target: branch diff against 8b615f8 (c48aaad)
Verdict: needs-attention

라운드 1/2: 출시 보류. 고정 revision에서 A2·A3·A4·A6을 깨는 실패 경로 4개를 확인했다. 기존 green gate는 이 경쟁·실패 경로를 검사하지 않으며 E7도 미충족이다.

Findings:
- [medium] 펼침 저장과 늦은 목록 응답이 마지막 사용자 선택을 되돌린다 (crates/app/web/js/rail.js:185-195)
  [확인] loadFolders는 응답 전체를 교체하고 keepOrder는 pos만 보호한다. toggleFolder에는 저장 직렬화·세대 검사가 없고 실패 시 현재 f.open을 반전한다. 고정 blob 함수의 메모리 재현에서 ① 접기 전 시작한 GET이 성공한 PATCH 뒤 도착하면 화면이 다시 펼쳐지고 ② 접기→펼치기 중 첫 PATCH만 실패하면 두 번째 PATCH가 성공해도 화면은 접힌다. DB와 화면·aria-expanded가 어긋나며 재시작 후 마지막 선택과 다른 상태가 나타날 수 있다(A3). E5는 순차 API 왕복만 검사한다.
  Recommendation: 폴더별 펼침 저장을 직렬화하고 마지막 의도·세대를 보관하라. 목록 응답은 진행 중인 최신 의도를 보존하고, 실패 복구는 해당 세대에만 적용하라. 늦은 GET과 연속 클릭의 부분 실패를 회귀 시험에 추가하라.
- [medium] 가로 레일에서도 폴더는 세로로 쌓여 끌기 목표를 잘못 고른다 (crates/app/web/app.css:1205-1207)
  [확인] 720px 이하에서 #rail은 row지만 새 .rail-folders·.rail-folder·.rail-folder-body는 column을 유지한다. tileGrab은 #rail 방향만 보고 모든 같은 절 타일의 X 중심으로 railSlot을 호출한다(drag.js:175,204~209). 따라서 세로로 쌓인 폴더·안쪽 타일은 X 중심이 같아 Y 위치와 무관하게 첫 항목만 목표가 된다. 고정 함수에 이 배치의 rect를 준 재현에서 첫 폴더를 세 번째 아래로 끌어도 moveItem 호출은 0회였다. 실제 브라우저 배치는 CSS에서 추론했으며 실 화면은 미실행이다. A4의 폴더 순서 끌기와 폴더 내부 자리 옮기기가 좁은 화면에서 깨진다.
  Recommendation: 가로 레일에서 폴더 묶음과 내부 타일의 배치·끌기 축을 일치시키거나, tileGrab이 해당 절의 실제 배치 축을 사용하도록 하라. 좁은 화면에서 첫·중간·마지막 폴더 및 폴더 내부 타일의 실제 포인터 끌기를 E7에 포함하라.
- [medium] 넣기·빼기 실패가 무조건 성공 메시지로 덮인다 (crates/app/web/js/folders.js:138-141)
  [확인] placeInFolder는 PUT 오류를 잡고 반환값 없이 정상 resolve한다(rail.js:200~206). 이 호출자는 결과를 확인하지 않고 '폴더 … 에 넣었습니다'를 기록하며 빼기 경로도 동일하다(156~159). 메모리 재현에서 거절된 PUT의 '폴더에 넣기 실패'가 호출자 성공 안내로 덮였다. 삭제된 타일·폴더의 400 응답이나 저장 오류에서도 소속은 그대로인데 성공처럼 보인다(A2). '새 폴더 …' 경로 역시 넣기가 실패해도 폴더 만들기 성공만 안내한다.
  Recommendation: placeInFolder가 성공 여부를 반환하거나 오류를 전파하게 하고, 넣기·빼기·만들고 넣기 호출자가 성공한 경우에만 성공 안내를 기록하라. PUT 실패 시 실제 소속과 오류 메시지가 유지되는 시험을 추가하라.
- [medium] 상대 삭제와 폴더 넣기가 교차하면 지울 수 없는 고아 소속이 남는다 (crates/core/src/peers.rs:136-139)
  [확인] peers::remove는 소속 DELETE와 peers DELETE를 별도 autocommit으로 실행하며 remove_spki도 같다. Node와 Chat은 서로 다른 DB 연결·Mutex를 사용하므로 이 사이에 API의 rail_folders::put 트랜잭션이 들어올 수 있다. 두 SQLite 메모리 연결에서 'forget 완료→put이 아직 존재하는 peer를 검사하고 소속 INSERT·commit→peer DELETE' 순서를 실행하면 삭제된 peer의 소속 행이 남았다. 운영에서 같은 스케줄 발생은 추론이다. 외래 키도 없어 A6을 위반하며 GET은 유령 소속을 계속 반환하고 put(None)조차 없는 peer라고 거절해 개별 정리가 불가능하다. E1의 순차 삭제 시험은 이를 놓친다.
  Recommendation: remove와 remove_spki의 공유 정리·폴더 소속 정리·상대 삭제를 동일한 BEGIN IMMEDIATE 트랜잭션으로 묶어 put과 직렬화하라. 서로 다른 연결의 넣기·삭제 경쟁 후 고아 소속이 0개인지 검사하라.

Next steps:
- A2·A3·A4·A6의 위 실패 경로를 수정하고 동작·경쟁 시험으로 검증한다. literal 존재 검사와 순차 API 왕복만으로 E4·E5를 충족 처리하지 않는다.
- E7에서 좁은 화면의 폴더·내부 타일 끌기와 키보드 메뉴·aria-expanded, 폴더 0개 상태의 A7을 실측한다.
- 워크스페이스 빌드·전체 시험·브라우저 검증은 이번 읽기 전용 리뷰에서 재실행하지 않았다. 후속 리뷰는 라운드 2/2로 한정한다.
```

### Codex 라운드 2 — 대상 `874d5ba` (dispatch `ctx_48068e63546f`)

원문 첫 줄: `요청 1z-25-eval-codex · revision 874d5ba2ae56c7b1b6c8ec54be6b189c846d17e9 · 라운드 2/2`

```text
# Codex Adversarial Review

Target: branch diff against 8b615f8 (874d5ba)
Verdict: needs-attention

출하 보류. 라운드 2/2에서 R1-1 펼침 경쟁의 잔존을 재현했고, R1-4 메뉴의 긴 목록 경계도 남았다. 고정 리비전 정적 검토와 원본 함수의 메모리 대역 재현이며, 빌드·실 브라우저 검증은 수행하지 않았다.

Findings:
- [high] R1-1 수정 후에도 늦은 GET과 실패 처리로 마지막 펼침 상태가 유실됨 (crates/app/web/js/rail.js:202-207)
  [확인] PATCH 성공 즉시 openWanted를 지우지만 loadFolders는 요청 시작 시 펼침 세대를 기록하지 않는다. 원본 함수 대역에서 GET 시작 → 접기 PATCH 성공 → 옛 GET(open=true) 도착 순서로 실행하니 기대 false가 true로 되돌아갔다. keepOrder는 pos만 보호한다. 또 첫 PATCH가 저장된 뒤 응답만 실패한 상황에서 두 번째 펼치기를 대기시키면 catch가 새 바람까지 지워 PATCH가 한 번만 전송되고 마지막 펼치기가 사라졌다(기대 true, 실제 false). 후자는 응답 유실을 주입한 재현이며 실 네트워크 발생 여부는 확인 필요다. A3와 R1-1 조치의 보장이 깨지고 E5의 순차 API 시험·literal 단정은 이를 검출하지 못한다.
  Recommendation: 폴더별 변경 세대와 마지막 원하는 값을 유지하고 GET 시작 세대보다 새 변경을 오래된 응답이 덮지 못하게 하라. 실패한 전송의 세대와 현재 세대가 다르면 새 바람을 보존해 다음 PATCH를 보내라. 성공 후 늦은 GET 및 저장 후 응답 유실+후속 클릭을 결정적 대역 시험으로 추가하라.
- [medium] 폴더 대상이 많으면 메뉴 아래 항목에 접근할 스크롤이 없음 (crates/app/web/js/folders.js:138-140)
  [확인] targets 전체와 '새 폴더 …'를 #float의 직접 자식으로 넣는다. core/float.js의 openFloat는 top만 최소 8px로 보정하며, app.css의 .float에는 max-height·overflow-y가 없다. [추론] 예를 들어 높이 720px에서 대상 폴더 26개의 32px 단추와 간격은 화면 높이를 넘으므로 아래 폴더와 새 폴더 항목이 화면 밖에 남아 포인터로 선택할 수 없다. 높이 936px 대역을 openFloat에 주면 top=8px, bottom=944px로 남았다. 실제 렌더링은 확인 필요지만 R1-4의 위치 보정만으로는 이 경계를 막지 못하며 A2 메뉴 경로가 목록 크기에 따라 끊긴다.
  Recommendation: 폴더 대상 목록을 viewport 높이로 제한한 스크롤 컨테이너에 넣고 새 폴더 동작도 접근 가능하게 유지하라. 많은 폴더와 낮은 viewport에서 실제 스크롤·마지막 항목 클릭·키보드 초점 노출을 E7로 확인하라.

Next steps:
- 펼침 변경과 GET 응답에 세대를 적용하고, 이전 전송 실패가 후속 입력을 지우지 않게 수정한다.
- 폴더 메뉴 높이와 스크롤을 제한하고 긴 목록·낮은 화면을 포함해 미충족 E7을 검증한다.
- 라운드 2/2 하드 스톱에 따라 잔존 지적과 조치 판단을 인계하고 추가 리뷰는 시작하지 않는다.
```

대조: Codex 라운드 1 지적 4 = Antigravity R1-1 · R1-2 · R1-3 · R1-5 와 같은 결함(새 결함 없음, R1-4 초점 지적 없음). Codex 라운드 2 지적 1 = Antigravity R2-1 과 같음, 지적 2(폴더 대상이 많으면 메뉴가 화면을 넘고 스크롤이 없음 — `.float` 에 `max-height` · `overflow` 없음, `app.css:721`)는 **Codex 만** — 사실, 아래 미조치.

## 미조치 지적

| 지적 | 판단 | 사유 |
| --- | --- | --- |
| Codex 비교 R2-2 — 폴더로 옮기기 하위 메뉴(·모든 떠 있는 메뉴)가 화면 높이를 넘으면 스크롤 없음(`.float` 높이 제한 없음) | 사실 | 조건 대기 — 비교 리뷰 지적이라 고칠지 사용자 결정(폴더 약 20개 이상 · 낮은 화면에서만) |
| E7 실 화면(다크 · 가로 레일 끌기 · 라운드 2 수정분) 사용자 미확인 — 라운드 2 수정은 재리뷰 없이 literal 시험만 | 사실 | 조건 대기 — 후속 Task 1z-26(레일 필터) 실 화면 확인 |
| E8 — 워크스페이스 시험 중 `update` 3건 실패(1z-25 밖 — `68d1c79` 가 시험 `pe()` NUL 바이트를 공백으로 바꿈, Windows) | 사실 | 조건 대기 — 1z-26 에서 수정 |

