# plan — 1z-26.ui-minor

의도 · 결정 정본은 [intent](intent.md)(승인 2026-12-07, 결정 1 ~ 12). 유형 = 추가개발(닿는 곳 실측 · 바뀌면 안 되는 것도 gate). 버전 1.4.12 · DB 스키마 35.

## 목표

1207 요청 9 항목을 한 번에 다듬는다 — 레일 폭 자석 제거, 에이전트 저장 alert 제거, 새 아이콘 색 = 흰색, 레일 폴더 → **필터**(연필 메뉴 · 색),
개요 페어링 해제 상대 삭제, 사이드바 대화 줄 AI 캐릭터 · 대화 이름 글자색, 세부정보 순서 · 접힌 진행, 대화 머리 북마크 / 요청 목록, 제목 앞 사람 아이콘 제거.
1z-25 에서 넘어온 `update` 시험 고정값도 고친다.

### 성공 기준(intent 사본)

- A1: 레일 손잡이로 놓은 폭(64 ~ 360px) 유지 · 다시 열어도 같음, 72 · 168 로 붙지 않음, 120px 이상 = 작게 모양, ← / → = 크게 · 작게 기본 폭.
- A2: 에이전트 "저장" 성공 · 실패 = 상태 문구(팝업 없음), 웹UI `window.alert` 0.
- A3: 새 에이전트 · 상대 · 그룹 · 필터 처음 색 = `white`, 있던 행 색은 업그레이드 뒤 그대로.
- A4: 레일 문구 '폴더' → '필터'(단추 · 메뉴 · 상자 · 상태 문구 · 접근성 이름), 아이콘 filter, 펼침 / 접힘 그대로.
- A5: 필터 타일 마우스 오버 · 초점 → 오른쪽 연필 → 이름 · 색 7 · 삭제, 색 저장(스키마 35), 오른쪽 클릭 메뉴 그대로.
- A6: 개요(목록 · 미리보기) 페어링 해제 상대 절 '삭제' → 확인 뒤 그 상대 대화 · 글 · 북마크 · 요청 이 PC 에서 지움, 페어링된 상대 절에는 없음.
- A7: 사이드바 대화 줄 머리 = 그 대화 에이전트 AI 캐릭터(보낸 = 상대 에이전트 · 모르면 로봇, 받은 = 내 에이전트, 공유 = 눈).
- A8: 대화 ⋯ '글자색 ▸'(기본 + 6색) → 사이드바 · 즐겨찾기 · 에이전트 응답 · 개요 목록 · 대화 제목에 반영, 다시 열어도 같음(이 PC 에만).
- A9: 세부정보 순서 = 대화 정보 · 관람자 · 에이전트 폴더 · 요청 · 북마크 · 진행, 진행 = 접힌 채 지금 단계 · 펼치면 진행 단계 + 이 PC 실행.
- A10: 대화 머리 '북마크 n' · '요청 n' — 늘어나는 수, 누르면 단추 아래 목록, 고르면 그 글로 스크롤 · 강조, 0건 "없음".
- A11: 제목 앞 유형 아이콘에서 사람(문의)만 없음, 로봇 · 눈 그대로.
- A12: 바뀌면 안 되는 것 — 필터 안 타일 · 순서 · 끌기(D42), 레일 그룹(D37), 대화 나가기 · 삭제(D40), 피어 프로토콜, 워크스페이스 시험 전부(`update` 포함).

## 실측(plan 작성 시 — 기준 `9eb8764`)

| 닿는 곳 | 파일:줄 | 사실 |
|---|---|---|
| 레일 폭 | `crates/app/web/js/logic/rail.js:121-126` · `js/rail.js:428-477` · `js/shell.js:58-62` | `RAIL_W = {normal 72, small 168, split 120, min 64, max 240}`, 놓으면 `saveTileSize(railSize(w))` 만 저장 · `--rail-w` 지움 |
| 레일 폭 CSS | `crates/app/web/app.css:131-132 · 245-248 · 855-863 · 1002 · 1215-1217` | `--rail-w` = normal · small 두 값, 작게 이름 폭 `calc(var(--rail-w-small) - 64px)` |
| 화면 설정 저장 선례 | `crates/core/src/run_opts.rs:49-52 · 229-235` · `crates/app/src/notify.rs:332-341 · 384-386 · 551 · 803` | 사이드바 폭 `ui_side_width`(200 ~ 560, 범위 밖 400) — 같은 꼴로 `ui_rail_width` |
| alert | `crates/app/web/js/settings/agents.js:180 · 184` | 성공 · 실패 `window.alert`, `act(... "agent_msg")` 가 상태 문구 |
| 처음 색 | `crates/core/src/agents.rs:100-102`(INSERT 에 color 없음 → 열 기본 `agent-tile`, `db.rs:657`) · `peers.rs:79-86` · `groups.rs:116-124`(`TILE_COLOR_RANDOM`) | 새 상대 · 그룹 = 흰색 뺀 여섯 중 무작위 |
| 레일 폴더 | `crates/app/web/js/folders.js`(182줄) · `js/rail.js:133-165` · `js/tiles.js`(폴더로 옮기기 · 빼기) · `js/drag.js` · `js/logic/rail.js:128-170` · `index.html:49-51` | 문구 '폴더' · 아이콘 `folder`, 메뉴 = 오른쪽 클릭 |
| 폴더 저장 · API | `crates/core/src/rail_folders.rs` · `crates/app/src/rail_folders_api.rs:20-28 · 47-52` · `db.rs:774-793` | PATCH = 이름 · 펼침만, JSON 에 색 없음, 거절 문구 "같은 이름의 폴더가 있습니다" · `clean_name` 문구 |
| 개요 | `crates/app/web/js/home.js:27-87 · 89-` | 절 머리 `p` 없음 = "페어링 해제"(상대 행 없음 — `peers::remove` 는 대화를 남긴다 `core/src/peers.rs:136-143`) |
| 대화 지우기 | `crates/core/src/chat/conversation.rs:238-270` · `agent/src/chat/lifecycle.rs:77-86` | `delete_conversation` = 나가기(`Leave` 보낼 행) 뒤 로컬 지움 · 묘비 |
| 사이드바 줄 | `crates/app/web/js/sidebar.js:121-170` | 보낸 대화 줄(`sideList` · `out`) 머리 아이콘 없음, 그 밖 `kindChip` |
| 상대 에이전트 아이콘 | `js/rail.js:320-337` · `js/core/state.js:30` | `loadPeerAgents(id)` → `state.peerAgentIcons`(대화를 열 때 · 에이전트 화면에서만 부른다) |
| 대화 메뉴 | `crates/app/web/js/conv-menu.js:12-` | 그룹 체크 · 그룹에서 빼기 · 기록 삭제 · 나가기 |
| 대화 PATCH · 목록 | `crates/app/src/chat_api/conversation.rs:42-47 · 211-247` · `core/src/chat/conversation.rs:367-410` · `core/src/chat/mod.rs:207-221` · `app/src/chat_api/mod.rs:266` | title · starred 만 |
| 세부정보 | `crates/app/web/index.html:532-570` · `js/detail.js:15-110` | 절 순서 이 PC 실행 · 진행 · 대화 정보 · 에이전트 폴더 · 관람자 · 요청 · 북마크 |
| 대화 머리 | `index.html:215-246` · `js/conv.js:90-108` · `js/detail.js:200-204` | '북마크 n' = 세부정보 북마크 절로, 요청 단추 없음, `conv_kind` = `convKindIcon`(`logic/conv.js:196`), 글로 이동 = `#c/{대화}/m/{글}`(`conv.js:474`) |
| update 시험 | `crates/app/tests/update.rs:14 · 26` | `68d1c79` 가 원시 NUL 을 공백으로 바꾼 곳 두 줄 — 문서 주석(`PE  `) · `pe()` 고정값(`b"PE  "`) — Windows 3건 실패(1z-25 E8). `git show 68d1c79^:… \| grep -P '\x00'` 로 그 둘뿐 확인 |
| 상대 id 를 가진 표 | `crates/core/src/db.rs:66-69 · 245-248 · 476-481 · 551-555` | `conversations` · `outbox` · `shares` · `left_convs`(묘비) — `peers::remove`(`peers.rs:136-143`)는 공유 · 공유/나가기 보낼 행(`share::forget_peer`) · 폴더 소속만 지우고 대화 · 그 밖 보낼 행 · 묘비는 남긴다. 상대 id 는 `AUTOINCREMENT`(스키마 17 — `db.rs:358-368`)라 다시 페어링해도 옛 id 를 받지 않는다 |
| 라우터 상태 | `crates/app/src/peers_api.rs:102-113`(`Node`) · `chat_api/mod.rs:114`(`/api/peers/{id}/agents` 는 `Chat`) | 해제 상대 지우기는 `Chat`(DB) 이 필요 — `chat_api` 에 둔다 |

### 이번에 바뀌는 기존 시험(단정 값이 결정으로 바뀜)

| 시험 | 파일:줄 | 지금 단정 → 바뀐 단정 | 근거 결정 |
|---|---|---|---|
| 스키마 번호 | `crates/core/tests/paths.rs:42` | 34 → 35 | 설계 1 |
| 새 에이전트 색 | `crates/core/tests/paths.rs:634` · `crates/app/tests/chat_api.rs:168` | `agent-tile` → `white` | 결정 4 |
| 새 상대 · 그룹 색 | `crates/core/tests/paths.rs:750-760`(새 행 여섯 중 무작위) · `crates/app/tests/ux_api.rs:795` | 여섯 중 하나 → `white`(있던 행 = 스키마 29 무작위 단정은 그대로) | 결정 4 |
| 레일 폭 상수 | `crates/app/web/view.test.mjs:2664` | `max 240` → `360` | 결정 3 |
| 폴더 이름 거절 문구 | `crates/app/web/view.test.mjs:2974-2977` · `crates/core/tests/rail_folders.rs:32` | "폴더 이름은 1 ~ 40자" · "같은 이름의 폴더가 있습니다" → '필터' | 결정 6 |
| 1z-25 literal | `crates/app/tests/ux_literals.rs:613-617` | '+ 폴더' 단추 · folder 아이콘 → '+ 필터' · filter | 결정 6 |

### 바뀌면 안 되는 것(현재 값)

- 레일 폴더 시험 `an-core --test rail_folders` 5 통과 · `rail_folders_api` 3 통과, 그룹 · 순서 `groups_api` · `ux_api` 53 통과(1z-25 E1 · E2 · E6 측정) — 위 표의 문구 · 색 단정만 고치고 나머지 단정은 그대로.
- 웹UI '에이전트 폴더'(세부정보 절 · 폴더 보기 허용 · 작업 폴더) 문구 — `ux_literals.rs:603-607` 그대로(레일 '폴더' 만 바꾼다, 일괄 치환 금지).
- 페어링된 상대 대화의 ⋯ 나가기 · 삭제 = `Leave` 보낼 행 + 로컬 지움(D40) — 이번 '해제 상대 삭제' 는 다른 경로(보낼 행 없음).
- 대화 PATCH `title` · `starred` 응답 꼴 `{id, title, starred}` — `title_color` 를 더해도 두 키 그대로.
- 있던 에이전트 · 상대 · 그룹 · 폴더 색 — 스키마 35 업그레이드 뒤 그대로.
- 설정 '타일 크기'(`ui_tile_size` normal · small) 값 · 뜻 그대로(폭과 함께 저장).

## 설계

1. **스키마 35** — `rail_folders.color TEXT NOT NULL DEFAULT 'white'`(있던 폴더도 흰색 — 1z-25 는 색 고정이었다) · `conversations.title_color TEXT`(NULL = 기본).
2. **처음 색 흰색** — `agents::add` INSERT 에 `color = 'white'`, `peers` · `groups` 새 행 = `'white'`(`TILE_COLOR_RANDOM` 은 스키마 29 이전 행 옮기기 전용으로 남김 — 주석 고침). 화면 기본(`agentColor` 미지 값 → `agent-tile`)은 그대로. "처음 무작위" 를 말하는 주석(`agents.rs:25` · `groups.rs:115` · `run_opts.rs:62` · `db.rs:686`)과 masterPlan D21 · S4 #1z-15 문단(`masterPlan.md:263-266`)은 종결 환류에서 고친다(결정 4 가 #1z-15 '처음 무작위' 를 뒤집음).
3. **레일 폭** — 설정 `ui_rail_width`(64 ~ 360, 0 = 저장 안 함 → 크기 기본 폭). 놓으면 `{ui_rail_width: w, ui_tile_size: railSize(w)}` 한 번에 저장,
   ← / → · 설정 '타일 크기' 선택 = 그 크기 기본 폭(72 · 168)으로 `ui_rail_width` 도 맞춤. 저장 폭은 `#app` 의 `--rail-w-user` 로 넣고 넓은 화면(`@media (min-width: 721px)` — `app.css:854`)에서만 `--rail-w` 로 쓴다 — 좁은 화면 가로 레일(`app.css:697 · 1004 · 1220`, 1z-25 R1 지적 자리)은 지금 그대로. CSS 작게 이름 폭 = `calc(var(--rail-w) - 64px)`.
4. **alert 제거** — `act` 가 성공 · 실패 문구를 쓰므로 `window.alert` 두 줄만 지운다(`agentSavedText` · `agentSaveFailText` 는 `act` 의 반환 문구로).
5. **필터** — 화면 문구 · 접근성 이름 · 서버 거절 문구의 '폴더' → '필터'(내부 이름 · API · 표 그대로), 아이콘 `filter`. 필터 타일 오른쪽 연필(`:hover` · `:focus-within` 에 보임, 터치 = 초점) →
   떠 있는 상자(이름 칸 · 색 7 · 저장 · 삭제 — 삭제는 지금 확인 상자로). `PATCH /api/rail-folders/{id}` 에 `color`(`ICON_COLORS` 7), JSON 에 `color`, 필터 타일 아이콘 바탕 = `tileTint(color)`.
6. **해제 상대 삭제** — `POST /api/peers/{id}/forget` → `Chat::forget_peer`: 그 id 의 상대 행이 있으면 409(페어링된 상대는 D40 나가기 경로), 그 상대 대화(`peer_id = id`, 공유 사본 포함) 중 실행 중이 있으면 409,
   아니면 한 트랜잭션으로 그 id 의 대화마다 `chat::delete_conversation`(글 · 실행 · 세션 · 그룹 소속 · 공유 · 보낼 행) 뒤 남은 `outbox`(peer_id = id — 받을 상대가 없다) · `left_convs` 묘비(peer_id = id — id 가 다시 쓰이지 않아 쓸모없다)까지 지움 → 204.
   다시 페어링하면 새 id 라(`AUTOINCREMENT`) 지운 대화와 이어지지 않는다 — 상대가 옛 대화에 글을 보내도 그 상대는 이미 새 id 라 옛 묘비와 무관하게 새 대화로 받는다(지금 '해제 뒤 재페어링' 동작과 같음). 개요 목록 절 머리 · 미리보기 절 머리에 '삭제'(페어링 해제 절만) → 확인 상자 → 성공 문구 상태 줄.
7. **사이드바 AI 캐릭터** — `convItem` 머리: 보낸 = `agentTile(undefined, "small", state.peerAgentIcons.get(c.peer_id)?.get(c.agent))`(모르면 로봇), 받은 = 내 에이전트 색 · 아이콘, 공유 = `kindChip`.
   사이드바를 그릴 때 보이는 보낸 대화의 페어링 상대마다 `peerAgentsDue` 이면 `loadPeerAgents`, 받으면 목록 다시 그림(서명에 아이콘 열쇠).
8. **글자색** — `PATCH /api/conversations/{id}` `title_color`(`agent-tile` · `peer-1~5` · `""` = 기본), 목록 · 응답 JSON `title_color`. 대화 ⋯ 메뉴 '글자색 ▸'(기본 + 6, 고른 것 체크),
   이름 요소에 class `tc-{색}`(색 = 각 색 토큰의 글자용 진한 값 — 라이트 · 다크 대비 4.5:1, `css_tokens` 시험).
9. **세부정보** — 절 순서 바꿈, '진행' = `<details>` 접힘(요약 = 지금 단계 제목 · 상태, 펼치면 진행 단계 + '이 PC 실행' 소제목 목록). 실행 목록 읽기(`loadRuns`)는 펼쳤을 때만.
10. **북마크 · 요청 목록** — 머리 '북마크 n' 옆 '요청 n'(`detailReqs` 수), 누르면 `openFloat`(단추 아래) 목록 — 줄 = 본문 한 줄 · 시각(요청은 상태), 고르면 닫고 `go("#c/{대화}/m/{글}")`(스크롤 · 강조 기존 경로), 0건 "없음".
11. **사람 아이콘** — 대화 머리 `conv_kind` 는 `out` 이면 숨김(사이드바 · 개요 `kindChip` 은 그대로).
12. **update 시험** — `update.rs:26` `pe()` 를 `b"PE\0\0"` 이스케이프(원시 NUL 바이트 아님)로, `:14` 문서 주석은 `PE\0\0` 글자로, 고정값 회귀 단정 한 줄(`pe(b"")[0x40..0x44] == *b"PE\0\0"`).

## Stage

1. **core · API · 시험 고정값** — 스키마 35 · 처음 색 · `ui_rail_width` · 필터 색 · 대화 글자색 · `forget_peer` · 거절 문구 '필터' · update 시험 고침(E1 · E2 · E5 · E6).
2. **웹 — 레일 · 필터 · alert** — 레일 폭 · 필터 문구 / 아이콘 / 연필 상자 / 색 · alert 제거(E3 · E4).
3. **웹 — 대화 화면** — 개요 삭제 · 사이드바 AI 캐릭터 · 글자색 메뉴 · 세부정보 순서 / 진행 접힘 · 북마크 / 요청 목록 · 사람 아이콘(E3 · E4).
4. **문서 · 버전 · 실 화면** — 1.4.12, 사용자 가이드 · 매뉴얼(web-ui · an_core · an_app) · README 필요 시, 실 화면(E9), 회귀(E7 · E8).

5. **개정 1(intent 결정 13 ~ 16)** — 저장 단추 ✓(`core/dom.js` `saveQuiet` · `flashSaved` — 에이전트 · 연결 상대 상세, 필터 저장 문구 삭제) · 필터 아이콘 `building`(`app.css` `.ico-building`) ·
   머리 목록은 해시 이동 · 바깥 누름(떨어져 나간 요소 포함)에 닫힘(`#float` `data-head-list`) · 개요 유형 칩 `kindTag`(`core/widgets.js` — '보냄' accent / accent-soft · '받음' text / subtle(개정 4 — 옛 '요청' · '응답') · '관람' muted / subtle — 이미 대비를 재는 짝)(E10).
6. **개정 2 · 3(intent 결정 17 · 18)** — 둥글기 토큰 6 · 10 · 14(말풍선 · 미리보기 카드 = 큼), 레일 타일 = `--radius`(작게 모양 = `--radius-sm`), 넓은 화면(`min-width: 721px`)에서 `#sidebar` · `#main` · `#detail` = `--sp-2` 띄운 1px 테두리 둥근 판(바탕 `--bg`) ·
   메모 = 스키마 36 `conversations.memo`(TEXT, NULL = 없음) · core `chat::memo` / `set_memo` · `run_opts::clean_memo`(공백뿐 = 지움 · 4000자) · `GET` / `PUT /api/conversations/{id}/memo`(목록 JSON 에는 싣지 않음) ·
   세부정보 맨 위 `<details id="detail_memo_sec" open>` + textarea, `detail.js` `renderMemo` — 대화를 바꿀 때만 읽고(읽기 전 칸 잠금), 입력 1초 멈춤 · blur · 대화 바꿈 · 창 닫기 때 `SendLatest` 로 저장, 성공 문구 없음(E11).

## 영향 범위 · 위험

- 필터 문구를 바꾸며 1z-25 literal(`ux_literals.rs:613-617`)이 깨진다 — 같은 커밋에서 새 문구로(E4).
- 레일 폭 자유화로 작게 모양의 이름 칸 · 필터 안 들여쓰기 폭이 폭에 따라 달라진다 — 64 · 119 · 120 · 360 실 화면(E9).
- 사이드바에서 상대 에이전트 목록을 묻는 횟수 — `peerAgentsDue`(TTL) 로 상대당 한 번, 꺼진 상대는 재시도 간격.
- '해제 상대 삭제' 는 되돌릴 수 없다 — 확인 상자 문구에 "이 PC 에서만 · 되돌릴 수 없음", 페어링된 상대는 서버가 거절(E2).

## 평가 항목

- [ ] E1: A1·A3·A5·A8 저장 — 스키마 35(필터 색 기본 흰색 · 대화 글자색 열) · 새 에이전트 · 상대 · 그룹 · 필터 처음 색 white · 34 → 35 업그레이드에 있던 색 그대로 · 레일 폭 읽기(범위 밖 = 없음) · 대화 글자색 쓰기 / 지우기 · 해제 상대 대화 지우기(페어링 상대 거절)
  CHECK: cargo test -p an-core --test ui_minor
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E2: A1·A5·A6·A8 API — `ui_rail_width` 64 · 360 받음 · 63 · 361 400 · 필터 PATCH `color` 7 받음 · 그 밖 400 · 대화 PATCH `title_color` 받음 · 지움 · 틀린 값 400 · title · starred 응답 키 그대로 · `POST /api/peers/{id}/forget` 해제 상대 204(대화 · 글 사라짐) · 페어링 상대 409
  CHECK: cargo test -p coworkagent-app --test ui_minor_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E3: A1·A7·A9·A10·A11 화면 로직 — 레일 폭 자르기(63 → 64 · 361 → 360) · 모양(119 크게 · 120 작게) · 키 폭(72 · 168) · 사이드바 줄 머리 결정(보낸 = 상대 아이콘 · 모르면 로봇 · 받은 = 내 에이전트 · 공유 = 눈) · 진행 요약(지금 단계) · 북마크 / 요청 목록 줄(0건 "없음") · 머리 유형 아이콘(out 없음 · in · shared 그대로)
  CHECK: node --test --test-reporter=tap crates/app/web/minor.test.mjs
  EXPECT: /# fail 0/
  EVIDENCE: pending
- [ ] E4: A2·A4·A5·A8·A9·A10 문구 · 구조 — 웹UI `window.alert` 없음 · 레일 '+ 필터' 단추 · 필터 문구 · filter 아이콘 · 연필 단추 · 세부정보 절 순서 · 진행 `<details>` · 머리 '요청' 단추(literal), 옛 레일 문구 없음(ABSENT — `새 폴더` · `폴더로 옮기기` · `폴더에서 빼기` · `폴더 삭제` · `폴더 이름`), '에이전트 폴더' 문구 그대로, 글자색 `tc-*` 대비 4.5:1(라이트 · 다크)
  CHECK: cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E5: A12 update 시험 고정값 — Windows `update_*` 전부 · `pe()` 고정값 회귀
  CHECK: cargo test -p coworkagent-app --test update
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E6: A12 바뀌면 안 되는 것 — 레일 폴더(필터) · 그룹 · 순서 · 대화 나가기 / 삭제 기존 시험(문구 · 처음 색 단정만 '이번에 바뀌는 기존 시험' 표대로)
  CHECK: cargo test -p an-core --test rail_folders && cargo test -p coworkagent-app --test rail_folders_api --test groups_api --test ux_api --test chat_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E7: A12 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E8: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending
- [ ] E9: A1·A2·A4·A5·A6·A7·A8·A9·A10·A11 실 화면 — 라이트 · 다크, 레일 폭 64 · 119 · 120 · 360 · 다시 열기, 에이전트 저장 성공 · 실패, 필터 만들기 · 연필 · 색 · 삭제 · 펼침, 해제 상대 삭제, 사이드바 캐릭터, 글자색, 세부정보 순서 · 진행 펼침, 북마크 / 요청 목록 이동, 제목 앞 아이콘 + 1z-25 E7 흡수(크게 · 작게 · 좁은 화면 가로 레일에서 필터 넣기 — 메뉴 · 끌어 넣기 · 빼기 · 필터 순서 끌기 · 배지 · 고름 표시 · 필터 없을 때 지금과 같음, 저장 폭이 가로 레일에 새지 않음)
  EVIDENCE: pending
- [ ] E10: A13·A14·A15·A16 개정 1 — 유형 칩 글자 · 아이콘(보냄 · 받음 · 관람, logic) + literal(저장 단추 ✓ `saveQuiet` · 저장 완료 문구 없음 · 건물 아이콘 · 머리 목록 해시 이동 · 바깥 누름 닫힘 · 칩 색)
  CHECK: node --test --test-reporter=tap crates/app/web/minor.test.mjs && cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E11: A17·A18 개정 2 · 3 — 메모 core(쓰기 · 지우기 · 4000자 · 35 → 36 업그레이드) · API(GET · PUT · 400 · 404 · 목록에 없음) + literal(둥글기 토큰 · 둥근 판 · 메모 절 맨 위 · 자동 저장)
  CHECK: cargo test -p an-core --test ui_minor --test paths && cargo test -p coworkagent-app --test ui_minor_api --test ux_literals
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending

## 개정 기록

- 2026-12-07 · E10 · E11 추가(개정 1 ~ 3 — intent 결정 13 ~ 18), E10 제목 문구 정정(측정 범위 · 개정 4 '보냄' · '받음') — 사용자 지시(E9 피드백 · 라운딩 · 메모 · 칩 용어) · 위임 2026-12-07("승인. 완료까지 개발 진행."), EXPECT 완화 없음.
