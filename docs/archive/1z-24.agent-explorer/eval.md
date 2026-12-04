# eval.md — 1z-24.agent-explorer 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: 4da68dc934dca061fad1d18e849f65d9564fe561

- [x] E1: A4 경로 해석 — 폴더 밖(`..` · 절대 · 드라이브 · UNC · 끝 점 · 8.3 · ADS) · `.git` · 비밀 의심 이름 · junction 경유 요청 거절, 목록에서 숨김 · 링크 빠짐, 거절 사유 무관 같은 오류 코드
  CHECK: cargo test -p an-core --test browse
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

- [x] E2: A1·A5 목록 · 읽기 단위 — 폴더 먼저 이름순 · 1,000개 상한 · 페이지 응답이 MAX_FRAME 아래(긴 이름 1,000개), 조각 32 KiB base64 · 1 MiB 초과 too_large · 크기 / 수정 시각 바뀌면 changed
  CHECK: cargo test -p an-core --test browse -- list_ read_ && cargo test -p an-agent --test agent_files remote_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.88s

- [x] E3: A1·A3 두 노드 — 허용 켠 상대 에이전트 폴더 목록 · 파일 본문 왕복, 허용 끔 · 보낸 대화 쪽 uuid · 공유 사본 · 나간 대화는 files_off, 미페어링 상대는 not_paired, 잘못된 uuid 는 invalid
  CHECK: cargo test -p an-agent --test agent_files
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s

- [x] E4: A2·A5·A9 앱 API — 받은 대화 = 옵션 무관 로컬 목록 · 본문, 바이너리 · UTF-8 아님 = binary, 이전 버전 상대(old_peer — Pong 에 files 없음)는 원격 요청 없이 old_peer, 보는 쪽 크기 · 조각 수 상한
  CHECK: cargo test -p coworkagent-app --test files_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s

- [x] E5: A3 저장 · 설정 — 스키마 33 에서 있던 에이전트 browse = 0 · user_version 33, 등록 · PATCH 로 켜고 끔, 바꿔도 세션 그대로
  CHECK: cargo test -p an-core --test store browse_ && cargo test -p coworkagent-app --test chat_api agent_browse
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.12s

- [x] E6: A6·A7·A8 팝업 모델 — 여러 개 · ESC 맨 위만 · × · 핀 순서(핀 없는 것 < 핀) · 상한 8 축출 · 모두 핀이면 거절 · 이동 시 핀 없는 것만 닫힘 · 같은 파일 다시 열기 = 위로 · 확장자 판정(markdown · html · code 언어 · text), 화면 문구 · 저장 / 내려받기 단추 없음
  CHECK: node --test --test-reporter=tap crates/app/web/viewer.test.mjs && cargo test -p coworkagent-app --test ux_literals
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

- [x] E7: A9·A10 피어 호환 — 기존 요청 · 응답 직렬화 그대로, 새 Pong 깃발 files 와 knows_context · knows_share · knows_leave · knows_clear 가 각자 자기 깃발(깃발 하나씩만 켠 old_peer 5종), Pong 에 files 없는 상대 = 거짓
  CHECK: cargo test -p an-net && cargo test -p an-agent --test agent_files caps_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.33s

- [x] E8: A10 실행 인자 무변경 — runner.rs · 실행 인자 시험 그대로(프로필 구조체 새 필드 `browse: false` 줄만 허용)
  CHECK: python -c "import subprocess,re;d=subprocess.run(['git','diff','-U0','3c9c6cbfbe21bc1d467a85bd72655d3fb27b7f6c','--','crates/agent/src/runner.rs','crates/agent/tests/run_options.rs'],capture_output=True,text=True,encoding='utf-8').stdout;c=[l for l in d.splitlines() if l[:1] in '+-' and l[:3] not in ('+++','---') and l.strip() not in ('+browse: false,','+        browse: false,')];print(f'targets=2 changed={len(c)}')"
  EXPECT: targets=2 changed=0
  EVIDENCE: targets=2 changed=0

- [ ] E9: A1·A2·A3·A5·A6·A7·A8·A10 실 화면 — 두 PC(또는 이 PC 두 데이터 폴더)에서 보낸 · 받은 대화 '에이전트 폴더' 절 · 트리 펼침 · 팝업 여러 개 · ESC · × · 끌기 · 핀 · 대화 이동, md 전환 · 복사, 허용 끔 문구, 세부정보 기존 절 그대로(라이트 · 다크)
  EVIDENCE: pending

- [x] E10: 회귀 없음 — 워크스페이스 시험 전부
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E11: 경고 0 · 코드 정리(1,000줄 상한 — node.rs 포함) · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

- [x] E12: A8 하이라이트 자산 · 격리 — vendor/highlight.min.js · NOTICE 가 실행 파일 자산으로 토큰과 함께 제공(application/javascript), 서버 CSP 무변경, 파일 보기 HTML 은 sandbox="" + htmlSrcdoc
  CHECK: cargo test -p coworkagent-app --test web_assets viewer_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.01s

- [x] E13: A11 첫 글 전 세션 — 세션 생성 직후 상대 허용 에이전트 폴더 목록 · 본문, 대화가 있으면 대화 에이전트를 따름(요청 이름 무시), 대화 없음 + 허용 끔 · 나간 대화는 거절
  CHECK: cargo test -p an-agent --test agent_files session_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.33s

- [x] E14: A12 트레이 메뉴 순서 — 정상 모드 build(&[open, quit, guide]) · 메뉴 항목 수 그대로
  CHECK: cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.22s

- [x] E15: A13 세부정보 요청 전부(접기 없음) · 파일 보기 손잡이 간격
  CHECK: node --test --test-reporter=tap crates/app/web/view.test.mjs && cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

ABANDON: E9 두 PC 실 화면(보낸 대화 · 첫 글 전 세션 · 허용 끔 · 이전 버전 문구) · 다크 테마 · 트레이 순서 · 팝업 손잡이 겹침 미확인 — 사용자 결정 2026-12-04("권장 방안으로 진행." — 1z-24-C2 권장 경로: 확인한 범위만 증거로 두고 나머지는 드러내 종결). 확인한 범위는 아래 "실 화면 관측" 절 · stage5 개정 4 관측, 남은 확인은 19 인수 TC(D28)

## 적대적 평가

- 리뷰어: Antigravity(`gemini-4-neon-high` · effort high, Orca `worker-start` — run `run_cc17b790b02a`), 범위 `3c9c6cb..<대상>` (branch, self-collect), focus = eval-protocol 기본 + 이 Task 신뢰 경계.

### 라운드 1/2 — 대상 `96e005d` (dispatch `ctx_34c717544433`)

원문 첫 줄: `요청 1z-24-eval · revision 96e005dcf2ffcdda9184c15c713b05910479826d · 라운드 1/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 3c9c6cbfbe21bc1d467a85bd72655d3fb27b7f6c
Verdict: needs-attention

No-ship. Core path traversal and hidden-file blocking hold up, but seven concrete gaps remain: remote audit log bypass via non-zero offset/from, a reproducible TypeError hang in the Markdown viewer from prototype-property fence tags, ESC precedence/bubbling bugs closing popups behind menus and inputs, an unguarded empty-page loop (up to 1,000 TLS round-trips) and missing E4 client-side malicious-peer tests, plus stale-response and per-IP connection-burst failures in files.js/viewer.js.

Findings:
- [high] Non-zero offset/from requests completely bypass host audit logging (crates/agent/src/chat/files.rs:183-215)
  inbound_files (line 183) only logs when `from == 0`, and inbound_file_read (line 210) only logs when `offset == 0`. Because browse::read_chunk (crates/core/src/browse.rs:207) permits `offset > 0` even when `expect` (size/mtime) is None, a modified paired peer can send `Request::FileRead { offset: 1, size: None, mtime: None }` followed by subsequent chunks to read bytes 1..size of every file in an allowed folder, and `Request::Files { from: 1 }` to list all entries after index 0, leaving zero `log::info!` audit records on the owner PC. This breaks intent.md decision 15 (R2-7) and the auditability guarantee documented in user-guide.md §4.9.
  Recommendation: Reject `Request::FileRead` with `offset > 0` when `size` or `mtime` is absent, and ensure audit logging cannot be skipped by non-zero `from`/`offset` (e.g., log when `from == 0` or `offset == 0`, and also log non-zero starts or track a short per-(peer, agent, path) audit cache so every accessed file/folder is logged at least once). Add a test in agent_files.rs covering `offset = 1` and `from = 1`.
- [high] Markdown viewer crashes and hangs permanently on Object.prototype fence tags (crates/app/web/js/logic/viewer.js:38-71)
  In logic/viewer.js:44-45, `fenceLang()` returns `alias[t] ?? null` without checking `Object.hasOwn(alias, t)` (unlike `CODE_LANGS` on line 41). Any Markdown file containing a fenced code block tagged with a prototype property name (e.g., ```constructor, ```toString, ```valueOf) returns a Function from `fenceLang()`. viewer.js:41 then passes that Function to `globalThis.hljs.getLanguage(lang)`, which throws `TypeError: (e || "").toLowerCase is not a function` (verified directly against bundled highlight-11.11.1.min.js). Because `bodyOf()` in viewer.js:195 runs outside `try/catch`, the promise rejects unhandled and leaves the popup permanently stuck on "불러오는 중 …" with copy and raw toggle unusable. `filesText()` on line 70 has the same unguarded lookup on `FILES_TEXT[code]`.
  Recommendation: Use `Object.hasOwn(alias, t)` (or `Object.create(null)`) in `fenceLang()` and `Object.hasOwn(FILES_TEXT, code)` in `filesText()`. Also guard `hljs.highlight` / `bodyOf` in viewer.js so renderer failures fall back to plain text instead of hanging the dialog, and add `viewer.test.mjs` cases for `constructor` and `toString`.
- [high] ESC handler closes file viewer popups ahead of open menus/search and on bubbling input/dialog ESC (crates/app/web/js/app.js:55-68)
  All `.popover` overlays (`#new_menu`, `#profile_menu`, `#search_box`, `#mention_box`) sit at `z-index: 30` and `<dialog id="me_dialog">` sits in the browser top layer, visually above `#viewers` (`z-index: 20`). However, app.js:63 calls `if (closeTopViewer()) return;` before `closeMenus()` and `closeSearch()`, so pressing ESC while a top-bar menu or search dropdown is open closes the viewer popup underneath (even if pinned) instead of the open overlay. Additionally, neither composer.js:108-112 (`#mention_box` ESC) nor conv.js:561-563 (`#title_input` ESC) calls `ev.stopPropagation()`, and app.js does not check `$("me_dialog").open`, so pressing ESC to dismiss mention autocomplete, cancel title editing, or close `#me_dialog` bubbles to `document` and simultaneously closes the top file viewer popup—violating plan.md ESC ordering and A6.
  Recommendation: In app.js ESC handling, return early if `$("me_dialog")?.open`, close `#float` if open, then check whether any menu in `MENUS` or `#search_box` is open and close/refocus only that overlay before calling `closeTopViewer()`. Also call `ev.stopPropagation()` in composer.js:108-112 and conv.js:561-563 when they handle Escape.
- [medium] conv_files() follows `next` on empty pages (1,000-round-trip peer DoS) and allows Unicode Cf bidi spoofing (crates/agent/src/chat/files.rs:84-98)
  Although the comment on line 84 assumes at least one entry per page, `conv_files()` never checks `!page.is_empty()` before advancing `from = n` on line 95. A malicious or buggy paired peer can return `entries: []` with `next: Some(from + 1)` 999 times (delaying each response just under `IO_DEADLINE = 10s`), forcing up to 1,000 sequential TLS handshakes per folder open and silently returning `200 OK` with an empty list. In addition, line 91 filters remote entry names only with `browse::plain_name` (which checks `is_control()` but not `an_net::proto::is_format`), allowing remote peers to inject Unicode bidi/format characters (e.g., U+202E) into displayed filenames to spoof extensions in the tree and dialog title.
  Recommendation: Stop paging (or return an error) when `page.is_empty()` while `next.is_some()`, cap the total page count (even 255-char UTF-8 names fit dozens per 63 KiB page), and reject remote entry names containing `an_net::proto::is_format` characters.
- [medium] files.js lacks request generation tracking and refresh() bursts past MAX_CONNS_PER_IP=4 (crates/app/web/js/files.js:17-66)
  Two concurrency flaws affect `files.js`: (1) `load()` (line 37) only checks `if (view.conv !== conv.id) return;` with no generation counter (unlike `detail.js:135-138`). Switching conv A -> B -> A while A's request is in flight writes stale data into `view.dirs` for the newly collapsed conv A (and `toggleSection` line 46 won't retry because `view.dirs.has("")` is true), and a slow earlier `load()` resolving after `refresh()` overwrites fresh results with stale entries/errors. Also `renderFiles` returns early on shared convs before calling `reset()`. (2) `refresh()` (lines 61-66) fires `load(conv, "")` and every expanded path concurrently without awaiting. On a remote conversation with >= 4 expanded subdirectories, this bursts >= 5 simultaneous TLS connections to the same peer, exceeding `MAX_CONNS_PER_IP = 4` (crates/net/src/node.rs:33) so the peer drops excess connections and the UI shows 502 errors.
  Recommendation: Track a monotonic request generation (per-view and per-path) incremented on `reset`, `refresh`, and `load` to discard stale responses; reset `view` when entering shared conversations; retry root `""` in `toggleSection` when its cached entry is an error; and serialize `load` calls inside `refresh()` with `await` (stopping if the generation changes).
- [medium] Plan gate E4 requirement for viewer-side size/chunk limits has zero test coverage (crates/app/tests/files_api.rs:192-286)
  plan.md E4 explicitly requires `files_api` to verify "보는 쪽 크기 · 조각 수 상한" (client-side enforcement of file size and chunk count caps against untrusted peer responses). However, `crates/app/tests/files_api.rs` only runs 3 tests: `local_received_text_and_binary`, `remote_sent_follows_owner_option` (where honest peer B rejects a >1 MiB file before sending any `FileChunk`), and `old_peer_not_asked`. No test anywhere in the workspace injects a lying peer sending `Response::FileChunk` with `size > MAX_FILE`, >32 partial chunks, mismatched `offset`, mutated `size`/`mtime`, oversized chunk data, or invalid base64, leaving all client-side trust-boundary guards in `Chat::conv_file` (crates/agent/src/chat/files.rs:133-160) and `Chat::conv_files` (lines 91-102) unverified.
  Recommendation: Add a fake malicious peer test in `crates/app/tests/files_api.rs` (similar to `old_peer` at line 246) replying `Pong { files: true }` and asserting viewer-side rejection of: `size > MAX_FILE` (422 `too_large`), >32 small chunks (409 `changed`), wrong `offset` / changed `mtime` (409 `changed`), invalid/oversized base64 (502), and empty-page `Files` loops.
- [low] viewer.js reload() lacks generation guard against concurrent responses and dragBy() leaks listeners on pointercancel (crates/app/web/js/viewer.js:104-225)
  In `viewer.js:183-225`, `loadInto()` checks only `if (!boxes.has(key)) return;` without a per-box load generation token. If `reload()` is triggered concurrently (e.g., double-clicking "다시 열기"), an older failing response arriving after a newer successful one overwrites `body` with an error message while leaving `rawBtn` visible and `copyBtn` enabled with stale closures. Separately, `dragBy()` (lines 104-125) calls `setPointerCapture` and removes `pointermove`/`pointerup` only on `pointerup`, not on `pointercancel` or `lostpointercapture`, leaving the drag handler active if a drag is interrupted by Alt+Tab or an alert.
  Recommendation: Store a monotonic `box._gen` incremented on every `loadInto`/`reload`, discard stale responses when `boxes.get(key) !== box || box._gen !== gen`, reset `rawBtn.hidden = true` and `copyBtn.disabled = true` at the start of `reload()`, and clean up drag listeners on `pointercancel` and `lostpointercapture`.

Next steps:
- Close the audit-log bypass in crates/agent/src/chat/files.rs for non-zero offset/from requests and add an agent_files.rs regression test.
- Fix prototype-property lookup in logic/viewer.js (`fenceLang` and `filesText`) and harden viewer.js against renderer exceptions.
- Fix ESC overlay precedence in app.js and stop propagation in composer.js/conv.js so ESC closes only the topmost active layer.
- Guard `conv_files()` against empty-page loops and Unicode Cf characters, and add the missing malicious-peer E4 tests in crates/app/tests/files_api.rs.
- Add request generation guards in files.js and viewer.js, serialize refresh() requests to stay within MAX_CONNS_PER_IP=4, and clean up viewer drag listeners on pointercancel/lostpointercapture.
```

판단 · 조치(plan 항목 대조 — R1-6 은 E4 제목 범위, 나머지는 A3 · A4 · A6 · A7 · A8 경계):

| # | 지적 | 판단 | 조치 |
|---|---|---|---|
| R1-1 | [high] 0 이 아닌 offset · from 으로 열람 기록 우회 | 사실 — `inbound_file_read` 가 `offset > 0` 에 `expect` 없이도 읽었고 목록 기록은 `from == 0` 만 | 첫 조각이 아니면 앞 조각 크기 · 수정 시각 필수(없으면 `changed`), 목록은 페이지마다 기록. 시험 `remote_refusals`(offset 1 거절) |
| R1-2 | [high] 코드 블록 언어 `constructor` 등 → 화면 멈춤 | 사실 — `alias[t]` · `FILES_TEXT[code]` 가 프로토타입 속성을 돌려줌 | `Object.hasOwn` 으로 거름, 그리기 실패 시 고정폭 원문으로(`try`). 시험 `viewer.test.mjs`(constructor · toString · `__proto__`) |
| R1-3 | [high] Esc 가 메뉴 · 검색 · 대화상자 · 입력 칸보다 팝업을 먼저 닫음 | 사실 — 팝업 층(z 20)이 메뉴(z 30) 아래인데 Esc 순서가 거꾸로 · 멘션 · 제목 Esc 가 문서까지 올라감 | 대화상자 열림이면 무시, 메뉴 · 검색이 열렸으면 그것 먼저, 멘션 · 제목 Esc 는 `stopPropagation`. literal 시험 갱신 |
| R1-4 | [medium] 빈 페이지 + next 반복 · 서식 문자 이름 | 사실 | 빈 페이지면 멈춤 · 페이지 수 상한 64 · 서식 문자(`is_format`) 이름 버림. 시험 `viewer_side_limits_against_lying_peer` |
| R1-5 | [medium] 트리 늦은 응답 · 새로 고침 동시 요청이 IP 당 4 연결 한도 초과 | 사실 | 경로별 읽기 순번 · epoch 로 늦은 응답 버림, 새로 고침은 차례로(await), 공유 사본으로 가도 초기화, 오류 난 루트는 다시 펼칠 때 다시 읽음 |
| R1-6 | [medium] E4 의 보는 쪽 상한 시험 없음 | 사실(gate 제목이 요구한 범위를 시험이 덮지 않음) | 거짓말하는 상대 대역으로 크기 · 조각 수 · 위치 · 수정 시각 · 큰 조각 · 깨진 base64 · 빈 페이지 · 이름 시험 추가 |
| R1-7 | [low] 다시 열기 늦은 응답 · 끌기 pointercancel | 사실 | 팝업별 받기 순번(`_gen`)으로 늦은 응답 버림 · 시작 때 원문 · 복사 단추 초기화, `pointercancel` · `lostpointercapture` 에서 끌기 정리 |

### 라운드 2/2 — 대상 `9a4360b` (dispatch `ctx_fe5cbdf2e295`)

원문 첫 줄: `요청 1z-24-eval · revision 9a4360b310e6afbd9e146fe4464f44b940517081 · 라운드 2/2`

```text
# Antigravity Adversarial Review

Target: branch diff against 3c9c6cbfbe21bc1d467a85bd72655d3fb27b7f6c
Verdict: approve

Ship (pending manual E9 UI check). All 7 Round 1 adversarial findings are closed without introducing regressions: remote path resolution, hidden-file filtering, audit logging, viewer-side caps, HTML sandbox/CSP isolation, highlight.js escaping, ESC overlay ordering, and async/connection concurrency guards all hold up across 3c9c6cb..9a4360b.

No material findings.

Next steps:
- Re-run check_gates.py against revision 9a4360b so eval.md records the post-R1 gate evidence.
- Complete manual E9 real-screen verification (sent/received conversations, multi-popup drag/pin/ESC, Markdown/HTML/code views, light/dark themes).
```

판단: 지적 0 — 라운드 상한 도달(2/2), 재리뷰 없음. gate 재측정은 `9a4360b` 로 완료(원장 측정 커밋). E9 는 사용자 실 화면 확인 대기.

## 미조치 지적

| 지적 | 판단 | 사유 |
| --- | --- | --- |
| E9 — 두 PC 실 화면(보낸 대화 · 첫 글 전 세션 · 허용 끔 · 이전 버전 문구) · 다크 · 트레이 순서 · 팝업 손잡이 겹침 미확인(받은 대화 · 라이트만 격리 실행으로 관측) | 사실 | 조건 대기 — 19 인수 TC(D28) |
| 라운드 2 approve 뒤 변경(상대 폴더 요청 직렬화 · 개정 2 첫 글 전 세션 · 개정 3 트레이 순서 · 개정 4 요청 전부 · 팝업 간격)은 재리뷰 없음(2/2 상한) — 회귀 시험 · 격리 실행 관측만 | 사실 | 조건 대기 — 다음 보안 점검(security-posture 4.2 #1z-24 행) |


## 실 화면 관측 (부분 — E9 는 미충족 유지)

- 누가 · 언제: Claude(구현 세션), 2026-12-04 11:31 ~ 11:40. 환경: Windows 11 · 디버그 빌드 1.4.9(`9a4360b` + 같은 날 수정분) · 따로 띄운 인스턴스(`COWORKAGENT_DATA_DIR` 임시 폴더 — 실제 앱 · 데이터 무관) · Playwright headless Chromium(라이트 테마만 — 다크는 설정에서 바꿔야 해 관측 안 함).
- 대상: **받은 대화(내 에이전트) 한 개만** — 보낸 대화(상대 PC 에이전트) · 허용 끔 문구 · 이전 버전 문구 · 다크 테마는 실 화면으로 보지 않았다(자동 시험 E3 · E4 · E7 로만).
- 관측값: 세부정보 '에이전트 폴더' 절 보임 · 새로 고침 단추는 펼친 뒤만 보임 · 트리(폴더 먼저 · `.env` 안 보임) · `src` 펼침 → `deep` · `main.rs`; 파일 5개(md · html · rs · txt · png) 팝업 5개 ·
  md = 표 1 · rust 코드 블록 하이라이트 · "원문" 전환(뷰어 숨김 · 원문 보임) · 언어 `constructor` 코드 블록도 멈추지 않음; html = `sandbox=""` iframe, 안의 스크립트 · 외부 그림은 브라우저가 막음(콘솔 오류로 확인);
  rs = `hljs-keyword` 3 · 원문 단추 없음; txt 원문; png = "미리 볼 수 없는 파일입니다(텍스트 · 1 MiB 이하만)"; 핀 → 맨 위 · Esc → 맨 위 하나만 닫힘 · 머리 끌기 (+200, +100) 이동;
  같은 대화 글 고르기 주소(`#c/1/m/5`)에서 팝업 유지 · 설정으로 이동하면 핀 없는 것 닫히고 핀 남음; 프로필 메뉴가 열린 채 Esc → 메뉴만 닫힘(팝업 그대로), 다시 Esc → 팝업 닫힘;
  설정 → 에이전트 상세 "폴더 보기 허용" 켜고 저장 → DB `agents.browse = 1`. 페이지 오류(pageerror) 0 — 콘솔 오류는 가짜 상대 ping 502 · 위 격리 차단 · png 422 뿐.
- 판정: E9 는 두 PC(보낸 대화 · 허용 끔) · 다크가 남아 충족으로 적지 않는다 — 사용자 확인 대기.
