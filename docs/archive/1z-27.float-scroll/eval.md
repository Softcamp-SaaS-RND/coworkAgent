# eval.md — 1z-27.float-scroll 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: 38173fba681f161d36f669260c40d9f168e1d4e4

- [x] E1: A1 상자 높이 제한 · 스크롤 · 항목 안 줄어듦 literal
  CHECK: cargo test -p coworkagent-app --test ux_literals --test css_tokens
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

- [x] E2: A1 실 화면 재현 — 필터 25개 · 1400 × 500 에서 상자가 화면 안 · 맨 아래 항목에 닿음(수동 — headless 재현 스크립트 수정 후 출력)
  EVIDENCE: 2026-12-07 Claude(이 세션) — scratchpad `menu-check.mjs`, 디버그 빌드(`72e18f4` 코드) · 임시 데이터 폴더 · Edge headless 1400 × 500 · 필터 25개 · 상대 타일 우클릭 → "필터로 옮기기": 수정 전 `bottom 935 > vh 500 · overflowY visible · lastInView false` → 수정 후 `top 8 · bottom 492 · clientH 482 · scrollH 925 · overflowY auto · lastInView true` (Windows 11). 라운드 2 수정(`f9f9b45`) 뒤 다시 돌려 같은 값

- [x] E3: A2 회귀 없음 — 워크스페이스 시험 전부(환경 의존 1건 제외)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

- [x] E4: A2 웹 시험 · 경고 0 · 코드 정리
  CHECK: node --test --test-reporter=tap "crates/app/web/*.test.mjs" && cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py
  EXPECT: PASS
  EVIDENCE: PASS — 제품 원본 126개 · 최대 925줄 · 이력 표식 0

- [x] E5: A3 병합 · 게시 — origin/main 트리 = 종결 트리, 릴리스 v1.4.12 Latest · exe 서명 Valid(SOFTCAMP CO.,LTD.) · 파일 버전 1.4.12(수동)
  EVIDENCE: 2026-12-07 Claude(이 세션) — origin/main `38173fb`(squash `32d6cc2` + 사용자 지시 레일 조정 amend · force-with-lease) 트리 = 로컬 코드 트리(`git rev-parse HEAD^{tree} origin/main^{tree}` 같음), `gh release create v1.4.12 --latest --target 38173fb` → releases/latest = v1.4.12, 사용자 서명본 `F:\coworkAgent.exe` `Get-AuthenticodeSignature` Valid · CN="SOFTCAMP CO.,LTD." · DigiCert 타임스탬프 · FileVersion 1.4.12 · SHA-256 `efcab02a…c40d4` = 게시 후 내려받은 파일 SHA, `cargo test -p coworkagent-app --test update -- --ignored real_` 2 passed


WEAK: E2 CHECK 없음 — 수동 gate(사람이 적은 EVIDENCE 로 판정)
WEAK: E5 CHECK 없음 — 수동 gate(사람이 적은 EVIDENCE 로 판정)

## 적대적 평가

- 리뷰어: Antigravity(`gemini-4-neon-high` · effort high, Orca run `run_6898b90dffaf`, 리뷰어 작업 폴더 `C:/Users/tskim/.claude/skills` — 대상 저장소 밖), 범위 branch · self-collect.
- 대상 작업 폴더 `git status` 리뷰 전후 같음(`eval.md` 미추적 1개 — check_gates 산출, 리뷰어가 만든 것 아님).

### 라운드 1/2 — 대상 `72e18f4` (dispatch `ctx_353cdbcefaea`, outcome worker_done)

원문:

```text
요청 1z-27-eval · revision 72e18f45ac58c6a1e997b396d1be89a80b8d4a31 · 라운드 1/2

{

  "verdict": "needs-attention",

  "summary": "No-ship: CSS max-height/overflow-y fixes vertical overflow on wide screens, but causes a horizontal scrollbar regression in .picker on narrow/short viewports, leaves narrow-screen (<=720px) horizontal rail menus (and their new vertical scrollbar) clipped off the right viewport edge, and lets right-aligned expandable menus overflow right when a vertical scrollbar appears.",

  "findings": [

    {

      "severity": "high",

      "title": "Narrow-screen horizontal rail menus clip off the right edge, hiding the new vertical scrollbar",

      "body": "Under @media (max-width: 720px) (crates/app/web/app.css:723-730), #rail switches to a horizontal bar (flex-direction: row), but openFloat() unconditionally treats any #rail anchor as a left-side vertical rail (side = anchor.closest('#rail') != null) and computes left = r.right + 8 without right-edge clamping. Because this change relies solely on CSS max-height/overflow-y without updating openFloat(), opening a long tile or '필터로 옮기기' menu from any tile in the right half of the narrow rail pushes #float past window.innerWidth, cutting off the right-side vertical scrollbar added by this change. Reproduced in headless Edge at 600x500 on a visible rail tile (anchor right=484): #float rendered at left=492, right=712 (112px outside the 600px viewport).",

      "file": "crates/app/web/js/core/float.js",

      "line_start": 16,

      "line_end": 22,

      "confidence": 0.95,

      "recommendation": "Only treat #rail as side-anchored when the rail is vertical (e.g. anchor.closest('#rail') != null && window.innerWidth > 720) and always clamp left with Math.min(..., window.innerWidth - w - 8) so #float and its scrollbar stay inside the viewport."

    },

    {

      "severity": "medium",

      "title": ".float overflow-y: auto triggers a spurious horizontal scrollbar regression in .picker dialogs",

      "body": "Adding overflow-y: auto to .float forces computed overflow-x to auto per CSS Overflow rules. .float has max-width: min(420px, calc(100vw - 16px)) with 8px padding and 1px border on each side (inner width at most calc(100vw - 34px), or calc(100vw - 51px) when a Windows vertical scrollbar appears), whereas .picker sets width: 380px; max-width: calc(100vw - 32px). Before this change .float had overflow: visible so the 2px discrepancy did not create scrollbars; now openGroupPicker ('대화 추가') spawns a horizontal scrollbar at viewport widths <= 414px (and <= 431px when vertical scrolling is active), stealing ~17px of vertical height and violating A2. Reproduced in headless Edge on 72e18f4: 360x500 (scrollW 344 > clientW 342), 400x500 (scrollW 384 > clientW 382), and 420x400 (scrollW 396 > clientW 387 with dual scrollbars).",

      "file": "crates/app/web/app.css",

      "line_start": 747,

      "line_end": 767,

      "confidence": 0.95,

      "recommendation": "Change .picker (crates/app/web/app.css:767) to max-width: 100% so it fits within .float's inner content box (including when a vertical scrollbar is shown)."

    },

    {

      "severity": "medium",

      "title": "Right-aligned expandable menus overflow the right viewport edge when vertical scrollbar appears",

      "body": "When 대화 ⋯ 메뉴 opens from #conv_more_btn near the right viewport edge without initial vertical overflow, openFloat() aligns its right edge to innerWidth - 8. Expanding '글자색 ▸' or '기록 삭제 ▸' via expandable() can push total height past calc(100vh - 16px) and introduce a ~15-17px Windows vertical scrollbar, widening #float. expandable() only re-clamps top (box.bottom > window.innerHeight - 8) and never re-clamps left, causing #float to exceed the right viewport edge and clip the scrollbar. Reproduced in headless Edge at 1400x500 on #conv_more_btn: before expansion left=1070, width=321.91, right=1391.91; after expanding '글자색 ▸' left=1070, width=336.91, right=1406.91 (+6.9px past viewport right edge).",

      "file": "crates/app/web/js/conv-menu.js",

      "line_start": 14,

      "line_end": 21,

      "confidence": 0.9,

      "recommendation": "In expandable() (crates/app/web/js/conv-menu.js:19-20), also re-clamp left when box.right > window.innerWidth - 8: if (box.right > window.innerWidth - 8) $('float').style.left = Math.max(8, window.innerWidth - box.width - 8) + 'px';"

    }

  ],

  "next_steps": [

    "Fix openFloat() in crates/app/web/js/core/float.js to disable side-anchoring on narrow horizontal rails (<=720px) and clamp left to window.innerWidth - w - 8.",

    "Change .picker max-width in crates/app/web/app.css:767 from calc(100vw - 32px) to 100% to eliminate the horizontal scrollbar regression inside .float.",

    "Re-clamp left in expandable() (crates/app/web/js/conv-menu.js:19-20) when expanding submenus widens #float past window.innerWidth - 8.",

    "Re-verify in headless Edge at 600x500 (narrow horizontal rail), 360x500 / 420x400 (.picker), and 1400x500 (right-aligned expandable menu) alongside the existing 1400x500 25-filter check."

  ]

}
```

판정 · 조치:

| 지적 | 판정 | 조치 |
|---|---|---|
| R1-1 [high] 좁은 화면 가로 레일 타일 메뉴가 오른쪽 끝 밖으로(`openFloat` 가 `#rail` 이면 늘 옆으로 열고 왼쪽 값을 자르지 않음) | 사실 — 이 변경 전부터 있던 결함이나 새 세로 스크롤바가 잘린다 | `float.js` — 넓은 화면(721px~)에서만 옆으로, 왼쪽 값은 늘 `innerWidth - w - 8` 로 자름. 600 × 500 재확인 `l 372 · r 592`(화면 600) |
| R1-2 [medium] `overflow-y: auto` 로 `.picker`('대화 추가') 가 좁은 화면에서 가로 스크롤바 | 사실(overflow-x 가 auto 로 계산됨) | `.picker` `max-width: 100%`. 360 × 500 · 420 × 400 재확인 `scrollWidth = clientWidth`(342 · 396) |
| R1-3 [medium] 펼침 메뉴(대화 ⋯ '글자색 ▸')가 세로 스크롤바로 넓어지면 오른쪽 끝 밖으로 | 사실(추론 포함 — 이 PC headless 는 스크롤바가 폭을 차지하지 않아 재현 안 됨, 리뷰어 측정은 +6.9px) | `conv-menu.js` `expandable` 이 왼쪽 값도 다시 자름 |

회귀 시험: `ux_literals` literal 4(`.picker` · 좁은 화면 아래로 열기 · 왼쪽 자르기 · 펼침 왼쪽 자르기).

### 라운드 2/2 — 대상 `550dc65` (dispatch `ctx_d326f952cbaf`, outcome worker_done)

원문:

```text
요청 1z-27-eval · revision 550dc653790e65d75bb13aafde5ef3f024fcc167 · 라운드 2/2

{

  "verdict": "needs-attention",

  "summary": "No-ship: 550dc65 fixes the .picker horizontal scrollbar regression, but narrow-screen (<=720px) right-edge clamping uses window.innerWidth/100vw which includes the 15-17px page vertical scrollbar and buries #float's scrollbar underneath it, and both openFloat() and expandable() measure #float's width while style.left pins it near the right edge, defeating right-edge clamping and crushing menu width.",

  "findings": [

    {

      "severity": "high",

      "title": "Narrow-screen clamping uses window.innerWidth and 100vw, burying #float's vertical scrollbar behind the page scrollbar",

      "body": "Under @media (max-width: 720px) (crates/app/web/app.css:723-724), #app changes to height: auto; min-height: 100vh;, so normal narrow-screen content causes the document itself to scroll vertically and render a ~15-17px classic Windows vertical scrollbar (documentElement.clientWidth = window.innerWidth - 15). However, 550dc65 clamps #float against window.innerWidth in openFloat() (crates/app/web/js/core/float.js:19) and expandable() (crates/app/web/js/conv-menu.js:21), while .float keeps max-width: min(420px, calc(100vw - 16px)) (crates/app/web/app.css:747); both window.innerWidth and 100vw include the page scrollbar width. Consequently, right-clamped menus and full-width .picker dialogs extend 7-9px past documentElement.clientWidth, burying roughly half of #float's own vertical scrollbar (or the right edge of .picker's primary button) behind the page scrollbar. Reproduced in headless Edge on 550dc65 with the realistic #app layout (pageScrollbar=15px): at 600x500 (clientWidth=585), #tile_10 -> '필터로 옮기기' (25 filters) renders at left=372, width=220, right=592 (7px clipped under page scrollbar); at 420x400 (clientWidth=405), .picker (25 convs) renders at left=8, width=404, right=412 (7px of .picker's 15px vertical scrollbar clipped); at 360x500 (clientWidth=345), .picker renders at left=8, width=344, right=352 (7px clipped).",

      "file": "crates/app/web/js/core/float.js",

      "line_start": 19,

      "line_end": 22,

      "confidence": 0.95,

      "recommendation": "Use document.documentElement.clientWidth and clientHeight instead of window.innerWidth and window.innerHeight in crates/app/web/js/core/float.js:19,22 and crates/app/web/js/conv-menu.js:20-21, and change .float max-width in crates/app/web/app.css:747 from min(420px, calc(100vw - 16px)) to min(420px, calc(100% - 16px)) so fixed-position max-width excludes the page scrollbar."

    },

    {

      "severity": "medium",

      "title": "openFloat() measures offsetWidth while stale style.left constrains #float, crushing menu width and overflowing the right margin",

      "body": "Neither closeFloat() nor openFloat() clears box.style.left/top before reading box.offsetWidth and box.offsetHeight (crates/app/web/js/core/float.js:17-18). Because #float is position: fixed with auto width, Chromium's shrink-to-fit sizing caps offsetWidth to the remaining space from the previous inline style.left to the right edge (down to min-width: 220px). Opening any wider menu after a narrower right-aligned menu — including clicking '필터로 옮기기 ▸' directly from 타일 메뉴 on a right-side narrow rail tile, or opening a wide 대화 메뉴 after a compact menu on #conv_more_btn — measures a truncated w, shifts left by too little, leaves #float flush with the right viewport edge, and forces menu text to wrap onto 2 lines inside fixed height: 32px buttons. Reproduced in headless Edge on 550dc65: (1) at 1400x500 (pageScrollbar=0) on #conv_more_btn, closing a 220px menu (style.left='1172px') then opening a 16-group menu (natural width 324.17px at left=1068, right=1392.17) instead renders at left=1164, width=236, right=1400 (+8px past the 8px margin, button text wrapping inside 32px height); (2) at 600x500 (clientWidth=585), opening 타일 메뉴 on #tile_10 (style.left='372px') then clicking '필터로 옮기기 ▸' with 25 ~20-char filters (natural width 280px) renders crushed at left=372, width=220, right=592 with wrapped 32px buttons.",

      "file": "crates/app/web/js/core/float.js",

      "line_start": 17,

      "line_end": 21,

      "confidence": 0.95,

      "recommendation": "Reset box.style.left = '0px'; box.style.top = '0px'; before measuring box.offsetWidth and box.offsetHeight in openFloat() (crates/app/web/js/core/float.js:17-18) so #float is always measured at its natural width and height before clamping."

    },

    {

      "severity": "medium",

      "title": "expandable() re-clamping measures constrained box.width at the pre-expansion left, leaving expanded menus past the 8px right margin",

      "body": "The R1-3 fix in expandable() (crates/app/web/js/conv-menu.js:19-21) reads box = $('float').getBoundingClientRect() while inline style.left is still pinned at its pre-expansion right-aligned position (leaving only 8px of slack to the viewport edge). When expanding '글자색 ▸' pushes #float past max-height and adds a 15-17px Windows vertical scrollbar, Chromium caps box.width at oldWidth + 8px during that measurement. Line 21 therefore shifts style.left left by only 8px instead of the full scrollbar width, and #float immediately expands into the newly available space, finishing past the 8px right margin (or past innerWidth on a 17px scrollbar). Reproduced in headless Edge on 550dc65 at 1400x500 (pageScrollbar=0) on #conv_more_btn: before expanding '글자색 ▸', left=1085, width=306.84, right=1391.84, floatScrollbar=0; after expanding '글자색 ▸', left=1077, width=321.84, right=1398.84, floatScrollbar=15 (+6.84px past innerWidth - 8; same for space-separated group names: left=1082, width=317.02, right=1399.02).",

      "file": "crates/app/web/js/conv-menu.js",

      "line_start": 19,

      "line_end": 21,

      "confidence": 0.95,

      "recommendation": "In expandable() (crates/app/web/js/conv-menu.js:19-21), save the current left (parseFloat(f.style.left) || 8), temporarily reset f.style.left = '0px' to measure the unconstrained expanded f.offsetWidth, set f.style.left = Math.max(8, Math.min(curLeft, vw - w - 8)) + 'px' (with vw = document.documentElement.clientWidth), and then re-clamp top against document.documentElement.clientHeight."

    }

  ],

  "next_steps": [

    "Switch right/bottom viewport clamping in crates/app/web/js/core/float.js and crates/app/web/js/conv-menu.js from window.innerWidth/innerHeight to document.documentElement.clientWidth/clientHeight, and change .float max-width in crates/app/web/app.css:747 to min(420px, calc(100% - 16px)).",

    "Reset box.style.left and box.style.top to '0px' before measuring offsetWidth/offsetHeight in openFloat() and before measuring expanded offsetWidth in expandable().",

    "Re-verify in headless Edge with classic scrollbars visible (pageScrollbar > 0 at 600x500 / 420x400 / 360x500 and floatScrollbar > 0 on #conv_more_btn expandable at 1400x500) that #float stays within clientWidth - 8 and does not wrap menu buttons."

  ]

}
```

판정 · 조치(상한 도달 — 수정 뒤 재리뷰 없음):

| 지적 | 판정 | 조치 |
|---|---|---|
| R2-1 [high] 자르기 · 폭이 `innerWidth` · `100vw`(페이지 스크롤바 포함) 기준 — 좁은 화면 페이지 스크롤바 밑에 상자 오른쪽이 묻힘 | 사실(이 PC headless 는 겹치는 스크롤바라 재현 안 됨 — 리뷰어 측정 7px) | `float.js` `placeFloat` = `document.documentElement.clientWidth` · `clientHeight` 기준, `.float` `max-width` · `max-height` = `calc(100% - 16px)` |
| R2-2 [medium] 앞 상자의 `style.left` 가 남은 채 `offsetWidth` 를 재 넓은 상자가 눌림 · 오른쪽 여백 넘침 | 사실 | `placeFloat` 가 먼저 `left` · `top` 을 0 에 두고 잰다. headless: 오른쪽 끝 좁은 상자 뒤 넓은 상자 `w 398 · r 1392`(칸 1400 − 8) |
| R2-3 [medium] 펼침 다시 자르기가 눌린 폭으로 잼 | 사실 | `expandable` 이 `placeFloat(지금 left, top)` — 0 에 두고 다시 잼 |

회귀 시험: `ux_literals` literal 4(폭 `100%` · `clientWidth` 기준 · 0 에 두고 재기 · 펼침 다시 두기). R1 의 `innerWidth` literal 2 는 대체.

## 평가 메모

- 라운드 2/2 수정은 상한이라 재리뷰 없음 — 리뷰어가 짚은 "공간을 차지하는 스크롤바" 조건은 이 PC headless(겹치는 스크롤바)에서 재현하지 못함, 코드는 `clientWidth` · `clientHeight` 기준으로 바꿈.
- Task 밖 사용자 지시(2026-12-07, "task 없이 바로") 레일 조정 3건이 같은 1.4.12 에 들어감 — 레일 둥근 판 · 간격 · 레일 메뉴 레일 밖(`openFloat` 가로 = 레일 오른쪽 + 8px). E1 ~ E4 는 그 뒤 커밋에서 다시 잼.
- 실 화면 확인(좁은 창 레일 메뉴 · '글자색 ▸' 펼침 · 필터 많은 "필터로 옮기기")은 사용자 기록 없음.

## 미조치 지적

없음
