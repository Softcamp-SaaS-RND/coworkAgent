# eval.md — 1z-22.tile-icon-set 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: 258f442af0623c6de6a27c7ef09b90ae4b49a7e5

- [x] E1: A1 흰색 — ICON_COLORS 끝 white(7) · 타일 색 검사가 white 받음 · 처음 무작위 색은 white 아님(여섯 중)
  CHECK: cargo test -p an-core --test paths icon_color_white
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out; finished in 0.36s

- [x] E2: A1 흰색 API — 에이전트 · 상대 · 그룹 · 나 색을 white 로 바꾸면 저장 · 다시 읽어도 남음
  CHECK: cargo test -p coworkagent-app --test chat_api --test ux_api --test groups_api white_color
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.21s

- [x] E3: A2 내장 그림 값 — set: + 22 열쇠는 받고, 밖 열쇠 · 빈 열쇠 · 경로 조각 · 뺀 두 그림은 거절, PNG 규칙 그대로
  CHECK: cargo test -p an-core --lib tile_icon_set
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s

- [x] E4: A2 내장 그림 API — 상대 · 그룹 · 나 아이콘을 set:{열쇠} 로 바꾸면 저장 · 다시 읽어도 남고, 밖 열쇠는 400 · 그대로
  CHECK: cargo test -p coworkagent-app --test ux_api --test groups_api tile_icon_set
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.22s

- [x] E5: A3 실행 파일 자산 — /tile-icons/ 22개 = TILE_ICONS · 토큰 없이 image/svg+xml · 표 밖 401, 각 SVG 에 script · href · foreignObject · on 속성 없음
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth tile_icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.01s

- [x] E6: A1·A2 화면 판정 — AGENT_COLORS 7(white 끝) = core · TILE_ICONS = core · tileIconUrl 목록 밖 null · tileTint white
  CHECK: node --test --test-reporter=tap --test-name-pattern=tile_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: # pass 1

- [x] E7: A4 바뀌면 안 되는 값 — PNG 타일 그림 규칙 · 피어 에이전트 아이콘 열쇠 왕복 그대로
  CHECK: cargo test -p an-core --lib alias_title_icon_rules && cargo test -p an-agent --test roundtrip remote_agent_icons
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.22s

- [x] E8: A1·A2 실 화면 — 타일 편집에서 내장 그림 · 흰색을 고르면 레일 · 줄 타일 · 말풍선 · 프로필 얼굴이 바뀌고, 에이전트 흰색은 투명 바탕(이 PC — 격리 데이터 디버그 빌드 스크린샷)
  EVIDENCE: 2026-12-03 15:3x Claude(구현 세션) · 격리 데이터(`COWORKAGENT_DATA_DIR` scratchpad) 디버그 빌드 1.4.6→작업 트리(stage 2 커밋 `29f559c` 코드) + Edge 헤드리스(Playwright) 스크린샷 — 타일 편집 '내장 아이콘' 격자 22(지금 값 눌림) · '나' = set:robot(파랑 바탕) · 그룹 = set:gear(초록 바탕) · 상대 = set:laptop + white(투명 바탕) · 말풍선 상대 얼굴 = 노트북 · 에이전트 white = 투명 위 올빼미, 라이트 · 다크 테마 같은 화면, 콘솔 오류 0(Windows 11 · Edge). 2026-12-03 15:52 사용자 확인 — 이 PC 1.4.7 release(실데이터) "정상 동작 확인"

- [x] E9: A4 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀 — #1z-21 원장 E10)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E10: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0


WEAK: E8 CHECK 없음 — 수동 gate(사람이 적은 EVIDENCE 로 판정)

## 적대적 평가 — 라운드 1/2

평가자: Orca 가 새로 띄운 Codex(`worker-start --agent codex --model gpt-6.1-sol --effort high`, 작업 폴더 `D:/dev/git/project/coworkAgent` — 대상 저장소 밖, `git -C` 로 읽기만).
Run `run_0f5406dc4a54` · Task `task_c47fc4ba8960` · Dispatch `ctx_44bdca933efb` · 터미널 `term_46c071ca-3a4c-4df7-b4a1-b0bfbd62c381`. 범위 `c5af152..48363ec`(self-collect),
메타 `요청 1z-22.tile-icon-set · revision 48363ec · 라운드 1/2`. 리뷰 전후 `git status` 깨끗 · HEAD `48363ec` 그대로. 리뷰어 Dispatch `worker-release` 로 정리.

```text
# Codex Adversarial Review

Target: branch diff against c5af152
Verdict: needs-attention

라운드 1/2 · c5af152..48363ec 읽기 전용 검토. A1의 투명 바탕과 결정 4의 마지막 선택 보장을 깨는 두 경로가 남아 출하 보류가 필요하다. 빌드·시험·실화면은 실행하지 않았다.

Findings:
- [medium] 흰색 얼굴 뒤에 부모 타일의 불투명 배경이 남는다 (crates/app/web/app.css:1147, confidence 0.92)
  [확인] 새 규칙은 내부 .tile-shape만 투명하게 한다. 그러나 나 레일·미리보기의 부모 .rail-btn.me는 --rail-2(app.css:307), 말풍선 .avatar는 --avatar-bg(:471), 프로필 .avatar-face도 --avatar-bg(:762)를 계속 그린다. railFace는 부모의 색을 바꾸지 않는다. [추론·실화면 미실행] white를 저장해도 나 타일은 흑연 면, 말풍선·프로필은 회색 면이 남아 A1·결정 2의 색 면 없음이 충족되지 않으며, 라이트 테마의 사람 모양은 #18181B 글자색이 #27272A 위에 놓여 식별도 어렵다. E6의 클래스 문자열·ux_literals의 CSS 존재 단정과 E8의 상대 내장 그림·에이전트 동물 관측으로는 이 조합을 잡지 못한다.
  Recommendation: white 상태를 얼굴의 바깥 컨테이너에도 전달하여 레일·미리보기·말풍선·주고받은 메시지·프로필의 배경을 함께 투명하게 하고, 라이트·다크에서 그림 없는 나·상대·그룹 및 내장 그림의 실제 합성 배경과 전경 대비를 검사하라.
- [medium] 진행 중인 업로드가 나중에 고른 내장 그림을 덮어쓴다 (crates/app/web/js/tiles.js:94-100, confidence 0.9)
  [확인] 내장 그림 클릭은 같은 tileEdit 객체의 icon만 바꾸고 파일 입력을 비운다(:94~100). 이미 시작한 iconFromFile은 FileReader와 Image.decode를 await하며, 완료 시에는 tileEdit 객체가 같은지만 검사한 뒤 edit.icon을 PNG로 덮어쓴다(:274~283). [추론·실행 미실시] 파일을 고른 직후 변환 완료 전에 set:robot 등을 누르면, 나중 선택한 내장 그림이 먼저 선택한 파일로 되돌아가 잘못 저장될 수 있다. 입력 value를 비워도 이미 시작한 변환은 취소되지 않는다. 이는 결정 4·A4의 마지막 선택 보장을 깨며 E4의 순차 PATCH 검사로는 드러나지 않는다.
  Recommendation: 아이콘 선택 세대 번호를 업로드 시작·내장 그림 선택·지우기마다 증가시키고, 업로드 결과와 오류는 시작 당시 세대가 여전히 최신일 때만 반영하라. 지연된 업로드 완료보다 내장 그림·지우기·후속 업로드의 최신 선택이 우선하는 회귀 검사를 추가하라.

Next steps:
- 두 경로를 수정하고 A1·결정 4를 직접 검증하는 검사로 E6·E8 및 업로드 전환 근거를 보강한 뒤 라운드 2/2에서 재검토한다.
```

판정 · 조치:
- 지적 1(흰색 얼굴을 감싸는 칸의 색 면) — **사실**. `app.css` `:is(.rail-btn, .tile-preview, .avatar, .avatar-face, .row-tile, .pm-av, .pa):has(> .tile-shape.tinted.white)` 투명,
  어두운 레일(`#rail`) 위 흰색 얼굴 선 = `--on-dark`(본문 색이면 레일 바탕과 같아 안 보임 — 결정 2 의 "본문 색" 을 레일에서는 레일 글자색으로 읽음). 회귀 = `ux_literals` CSS literal ·
  실 화면(격리 데이터 디버그 빌드): 그림 없는 '나' · 상대 흰색 + 그룹 톱니 흰색 — 레일 · 말풍선 · 프로필 색 면 없음, 라이트 · 다크, 콘솔 오류 0.
- 지적 2(늦게 끝난 그림 올리기가 나중 선택을 덮음) — **사실**. `tiles.js` `iconTurn`(내장 그림 · 지우기 · 올리기 시작마다 +1) — 올리기 결과 · 오류는 시작 차례가 최신일 때만. 회귀 = `ux_literals` 판정 literal
  (DOM · FileReader 시험 기반 없음).

## 적대적 평가 — 라운드 2/2

평가자: Orca 가 새로 띄운 Codex(같은 모델 · effort, 작업 폴더 `D:/dev/git/project/coworkAgent` — 대상 저장소 밖, 읽기만). Run `run_0f5406dc4a54` · Task `task_d4b9f86629d3` · Dispatch `ctx_7a7f1ca896ec` ·
터미널 `term_8ec0e03f-91d1-4d16-b8f3-e71aa12eb218`. 범위 `c5af152..984365c`(같은 base), 메타 `요청 1z-22.tile-icon-set · revision 984365c · 라운드 2/2`. 리뷰 중 문서만 커밋(`91aa343` intent 결정 2-1 — 범위 밖) · 작업 트리 깨끗. 리뷰어 Dispatch `worker-release` 로 정리.

```text
# Codex Adversarial Review

Target: branch diff against c5af152
Verdict: needs-attention

라운드 2/2 · c5af152..984365c 읽기 전용 검토. 라운드 1의 두 조치는 반영됐으나, 변환 중 저장하면 마지막 파일 선택이 조용히 유실되어 결정 4 충족 전 출하 보류가 필요하다. 빌드·시험·실화면은 실행하지 않았다.

Findings:
- [medium] 업로드 변환 중 저장하면 마지막 선택 대신 이전 내장 그림을 저장한다 (crates/app/web/js/tiles.js:282-286, confidence 0.88)
  [확인] 파일 선택은 iconTurn만 늘린 뒤 iconFromFile을 기다리며, 완료 전에는 edit.icon이 이전 set: 값으로 남는다(282~286행). submit은 변환 대기 없이 icon을 캡처해 전송하고(295~303·315~321행), 성공하면 편집기를 닫는다(325행). [추론·실행 미실시] 내장 그림 선택 → 큰 파일 선택 → 변환 완료 전 저장 순서에서는 이전 내장 그림이 저장되고, 늦은 파일 결과는 285행에서 폐기된다. 파일 변환이 저장 응답보다 먼저 끝나더라도 요청에 캡처된 값은 이전 그림이다. 결정 4의 마지막 선택 보장이 깨지는 조용한 성공이며, E4의 순차 API 검사와 ux_literals의 조건문 존재 검사는 이 경로를 검증하지 않는다.
  Recommendation: 현재 선택 세대의 변환 Promise와 처리 상태를 추적하고, submit이 해당 변환 완료 후 최신 icon을 캡처하도록 하거나 변환 중 저장을 막아라. 변환 실패 시 이전 값을 성공으로 저장하지 말고 오류를 표시하며, 내장 그림 → 지연 파일 선택 → 즉시 저장에서 최종 저장 값이 파일 PNG인지 검사하라.

Next steps:
- 잔여 지적과 정적 검토 한계를 eval.md의 최종 판정에 기록하고 라운드 2/2에서 종료한다.
- 현재 선택의 변환 완료와 저장을 동기화하고, 지연·실패·후속 선택 시 최종 저장 값을 검증한다.
```

판정 · 조치(라운드 상한 — 수정 뒤 재리뷰 없음):
- 지적 1(변환 중 저장 → 이전 내장 그림 저장) — **사실**. `tiles.js` 그림 올리기가 `edit.pending = {turn, done}` 을 두고, 저장은 마지막 선택이 그 변환이면 끝나길 기다려 그 값으로(못 만들었거나 그 사이 다른 선택 · 닫힘이면 저장 안 함 — 오류 글자는 올리기가 남김).
  회귀 = `ux_literals` 대기 literal · 실 브라우저(격리 데이터 디버그 빌드 + Edge 헤드리스 Playwright): 내장 그림 rocket 저장 → `me_icon = set:rocket`, 내장 그림 gear → 파일(PNG) 고름 → 곧바로 저장 → `me_icon = data:image/png…`, 페이지 오류 0.
- 문서: web-ui 매뉴얼(변환 중 저장).

## 미조치 지적

| 지적 | 판단 | 사유 |
| --- | --- | --- |
| R2 Next steps — 라운드 2 수정(변환 중 저장)은 재리뷰 없이 literal 시험 · 실 브라우저 한 경로만(변환 실패 · 실패 뒤 다른 선택 경로는 사람 확인 없음), 화면(DOM) 시험 기반 없음 | 사실 | 조건 대기 — DOM 시험 기반 도입 Task(결정 2-1 후보) |

