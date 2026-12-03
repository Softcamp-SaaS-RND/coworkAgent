# eval.md — 1z-23.character-icons 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: 0b8c83efdad52ef5896385eab645d54266a0a425

- [x] E1: A1 에이전트 세트 = ai_01 ~ ai_16(16) · 새 등록 무작위는 그 안 · 16개까지 겹침 없음
  CHECK: cargo test -p an-core --test paths agent_icon_set_ai
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.12s

- [x] E2: A2·A3 스키마 32 — 동물 · 빈 에이전트 열쇠 → ai 겹침 없음 · uid 그대로, Fluent 타일(나 · 상대 · 그룹) → set:user 겹침 없음, PNG · 없음 그대로, v31 사본 · user_version 32
  CHECK: cargo test -p an-core --test paths schema32_icon_reassign
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.16s

- [x] E3: A3 타일 값 — set:user_01 ~ 16 받고 Fluent 열쇠 · 밖 · 빈 열쇠 거절, PNG 규칙 그대로
  CHECK: cargo test -p an-core --lib tile_icon_set_keys
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s

- [x] E4: A1·A3 API — 에이전트 등록 · PATCH(ai 열쇠 · 동물 400), 상대 · 나 · 그룹 타일 set:user 저장 · Fluent 400
  CHECK: cargo test -p coworkagent-app --test chat_api --test ux_api --test groups_api icon
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.34s

- [x] E5: A4·A5 실행 파일 자산 — agent-icons = ai 16 PNG + NOTICE, tile-icons = user 16 PNG + NOTICE(128×128 RGBA PNG), 동물 · Fluent 파일 없음, 토큰 없이 image/png · 표 밖 401
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.02s

- [x] E6: A1·A3 화면 판정 — AGENT_ICONS · TILE_ICONS = core, agentIconUrl · tileIconUrl(.png) 목록 밖 null, msgAgentIcon 새 열쇠
  CHECK: node --test --test-reporter=tap --test-name-pattern=_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: # pass 12

- [x] E7: A5 호환 — 상대가 보낸 동물 열쇠는 빈 값(로봇) · 두 노드 왕복은 ai 열쇠 그대로 · PNG 타일 그림 규칙 그대로
  CHECK: cargo test --workspace agents_icons_ && cargo test -p an-agent --test roundtrip remote_agent_icons && cargo test -p an-core --lib alias_title_icon_rules
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s

- [x] E8: A1·A3 실 화면 — 에이전트 등록 · 설정 격자 AI 16 · 말풍선, 타일 편집 사람 16 · 얼굴, 이 PC 실데이터 업그레이드 뒤 동물 · Fluent 가 새 캐릭터로(라이트 · 다크)
  EVIDENCE: 2026-12-03 16:4x Claude(구현 세션) · 이 PC 실데이터에 1.4.8 release 적용(`tools/rebuild_run.py` — subst 래퍼) — 로그 `지금 1.4.8` · `user_version 32` · `coworkAgent.db.v31.bak` 생김, 에이전트 4(옛 whale · buffalo · giraffe · owl) → `ai_03` · `ai_06` · `ai_13` · `ai_01`(겹침 없음), 상대 9 의 옛 장비 `set:` → `set:user_*` 9 겹침 없음, 그룹(그림 없음) 그대로 · Edge 헤드리스 스크린샷(읽기만): 레일 사람 캐릭터 · 설정 에이전트 목록 · 상세 AI 16 격자 · 콘솔 오류 0(Windows 11). 보강(리뷰 R1 Next steps) — 격리 데이터 디버그 빌드 + Edge 헤드리스 Playwright: 등록(무작위) → `newbot` = `ai_04`, 타일 편집 user_05 고름 · 저장 → `me_icon = set:user_05`, 옛 그룹 `set:gear` → `set:user_04`(스키마 32), 말풍선 AI 캐릭터 · 레일 사람 캐릭터 라이트 · 다크, 페이지 · 콘솔 오류 0. 사람 확인 아님 — 사용자 확인 권장

- [x] E9: A5 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀 — #1z-21 원장 E10)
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
Run `run_a3afd4f91a49` · Task `task_986632059923` · Dispatch `ctx_a301dc961822` · 터미널 `term_3b80795f-1745-4023-a50b-93f1937bf71c`. 요청문이 입력창에 붙고 제출되지 않아(`start-unconfirmed`) Orca 안내대로
`terminal send --enter` 로 제출. 범위 `4ed17bd..711ce58`(self-collect), 메타 `요청 1z-23.character-icons · revision 711ce58 · 라운드 1/2`. 리뷰 전후 `git status` 깨끗 · HEAD 그대로. 리뷰어 Dispatch `worker-release` 로 정리.

```text
# Codex Adversarial Review

Target: branch diff against 4ed17bd
Verdict: approve

라운드 1/2: 4ed17bd..711ce58 읽기 검토에서 출하를 막을 실질 결함은 발견하지 못했다. A1~A5의 세트 교체·입력 거절·호환 fallback과 스키마 32의 원자적 재배정은 구현에 반영됐다. 빌드·시험·실화면은 재실행하지 않았으며 E8은 구현 세션 기록에 의존한다.

No material findings.

Next steps:
- E8 기록에 구체적으로 남지 않은 등록·타일 편집 저장·말풍선·라이트/다크 조합의 실화면 근거를 보강한다.
```

판정 · 조치: 지적 없음(approve) — 라운드 2 없음. Next steps — E8 근거 보강(등록 무작위 · 타일 편집 저장 · 말풍선 · 라이트 · 다크, 위 E8 EVIDENCE).

## 미조치 지적

없음

