# eval.md — 1z-21.agent-icon 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: bb3c6770f1ef877d969264fb92f4d24474c1397d

- [x] E1: A1 스키마 31 업그레이드 — 있던 에이전트 전부 ICONS 안의 열쇠, 30개 이하에서는 겹침 없음, user_version 31
  CHECK: cargo test -p an-core --test paths schema31_agent_icon
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 0.15s

- [x] E2: A2 아이콘 PATCH — 목록 안 값 저장 · 다시 읽어도 남음, 목록 밖 400 · 그대로, 등록 icon 지정 · 생략(무작위 ICONS 안) · 밖 400
  CHECK: cargo test -p coworkagent-app --test chat_api agent_icon
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.13s

- [x] E3: A4 실행 파일 자산 — /agent-icons/ 30개가 ICONS 와 이름이 같고 토큰 없이 image/png 로 열리며, 표에 없는 이름은 토큰 없이 401
  CHECK: cargo test -p coworkagent-app --test web_assets --test web_auth agent_icons
  EXPECT: /test result: ok\. [1-9][0-9]* passed/
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.03s

- [x] E4: A5 아이콘 변경이 세대(uid) · 세션을 바꾸지 않음(색 변경과 같은 꼴)
  CHECK: cargo test -p an-core --test paths agent_icon_keeps_uid
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 26 filtered out; finished in 0.14s

- [x] E5: A6 피어 프로토콜 호환 — 옛 꼴 Agents 는 icons 빈 배열, 새 꼴에 names 그대로, 모르는 열쇠 · 길이 불일치는 빈 열쇠
  CHECK: cargo test --workspace agents_icons_
  EXPECT: /test result: ok\. [3-9] passed/
  EVIDENCE: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 24 filtered out; finished in 0.00s

- [x] E6: A6 두 노드 왕복 — 받는 쪽 에이전트 아이콘 열쇠가 보낸 쪽 remote_agents 로 그대로 온다
  CHECK: cargo test -p an-agent --test roundtrip remote_agent_icons
  EXPECT: test result: ok. 1 passed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.21s

- [x] E7: A3·A6 말풍선 · 타일 아이콘 판정(msgAgentIcon 4경우 — in · out 상대 · out 내 자동 왕복 · shared/모름 = null, agentIconUrl 목록 밖 null, AGENT_ICONS = core ICONS)
  CHECK: node --test --test-reporter=tap --test-name-pattern=agent_icon crates/app/web/view.test.mjs
  EXPECT: /# pass [1-9]/
  EVIDENCE: # pass 7

- [ ] E8: A3·A6 실 화면 — 설정에서 아이콘을 바꾸면 설정 · 사이드바 · 검색 타일 · 그 에이전트 말풍선이 바뀌고, 상대 PC(새 버전)의 out 대화 말풍선 · 등록된 에이전트 줄에 같은 동물이 보임(수동 — 두 PC)
  EVIDENCE: pending

- [x] E9: 바뀌면 안 되는 값 — 대화 유형 아이콘(in = bot) · 발화자 칩(agent = bot) · AGENT_COLORS 6색 literal 이 그대로
  CHECK: python -c "import io;a=io.open('crates/app/web/js/logic/conv.js',encoding='utf-8').read();b=io.open('crates/app/web/js/logic/message.js',encoding='utf-8').read();c=io.open('crates/app/web/js/logic/agent.js',encoding='utf-8').read();k=[a.count('conv.dir === \"in\" ? \"bot\"'),b.count('kind: \"agent\", icon: \"bot\"'),c.count('export const AGENT_COLORS = [\"agent-tile\", \"peer-1\", \"peer-2\", \"peer-3\", \"peer-4\", \"peer-5\"];')];print('kept=%d/3'%sum(x==1 for x in k))"
  EXPECT: kept=3/3
  EVIDENCE: kept=3/3

- [x] E10: 회귀 없음 — 워크스페이스 시험 전부
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E11: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: # fail 0

ABANDON: E8 실화면 두 PC 확인(설정에서 아이콘 · 색을 바꾸면 설정 · 사이드바 · 검색 타일 · 그 에이전트 말풍선이 바뀜, 상대 PC(1.4.6)의 보낸 대화 말풍선 · 등록된 에이전트 줄 · 검색에 같은 동물, 상대가 바꾸면 60초 안 반영 · 오프라인 뒤 복구) — 수동 테스트는 프로토타입 인수 Task 에서 일괄(masterPlan D28), 19 TC 로 넘김. 이 PC 몫은 격리 데이터 디버그 빌드 + Edge 헤드리스로 확인 — 설정 상세 아이콘 격자 · 등록 폼 무작위 + 격자 · 등록된 에이전트 줄 · 말풍선(고른 색 바탕 위 동물) · 검색 상자, 콘솔 오류 0(work/stage3.md · eval 라운드 2). 자동 근거는 E5 · E6(두 노드 Rust) · E7(판정 함수)

## 적대적 평가 — 라운드 1/2

평가자: Orca 가 새로 띄운 Codex(`worker-start --agent codex --model gpt-6.1-sol --effort high`). 첫 시도 Dispatch `ctx_42e186de670b`(작업 폴더 `D:/dev/git/project/coworkAgent`)는 Codex 훅 확인 화면에서
10분 안에 준비되지 않아 실패(`never-ready` — 리뷰 미실시), 재시도 Dispatch `ctx_70983324da83`(Run `run_807813af270f` · Task `task_1e061184580f` · 터미널 `term_de18b595-1e2c-4ab2-9708-70852198bde5`) —
Orca 재시도가 작업 폴더를 대상 worktree 로 잡았다(읽기 전용 지시, 리뷰 전후 `git status` 깨끗 · HEAD `4081a3c` 그대로 — 바뀐 파일 없음). 사용자가 훅 화면에 답한 뒤 실행.
범위 `5d5863f..c9cc6fa`(self-collect), 메타 `요청 1z-21.agent-icon · revision c9cc6fa · 라운드 1/2`. 리뷰어 Dispatch `worker-release` 로 정리.

```text
# Codex Adversarial Review

Target: branch diff against 5d5863f
Verdict: needs-attention

라운드 1/2: A3·A6의 아이콘 표시 갱신 결함으로 출하 보류. 지정 revision을 읽기로만 검토했으며 빌드·시험은 실행하지 않았다.

Findings:
- [medium] 아이콘 변경을 에이전트 응답 목록의 렌더 서명에 포함해야 한다 (crates/app/web/js/sidebar.js:142, confidence 0.96)
  [확인] 이 줄은 a.icon을 그리지만 renderAgentConvs(:250)의 서명에는 [a.name, a.color]만 들어간다. [추론: 화면 미실행] 에이전트 응답 화면을 한 번 연 뒤 설정에서 아이콘만 바꾸고 돌아오면, 대화 데이터가 그대로인 동안 needsRender가 false여서 이전 동물이 남는다. 5초 갱신도 같은 서명을 사용하므로 A3 및 E8의 변경 반영을 충족하지 못한다. E7은 msgAgentIcon 등의 순수 함수만 검사해 이 경로를 놓친다.
  Recommendation: renderAgentConvs의 서명에 a.icon을 추가하고, 목록 최초 렌더 → 아이콘만 저장 → 같은 목록 재진입 시 기존 타일이 바뀌는 회귀 검증을 추가한다.
- [medium] 상대 아이콘 캐시의 갱신과 실패 후 재시도 경로가 필요하다 (crates/app/web/js/conv.js:197-199, confidence 0.94)
  [확인] wantIcons는 peerAgents.has가 false일 때만 조회한다. rail.js:219-222는 성공 시 이름 배열, 실패 시 null을 저장하므로 두 경우 모두 이후 has는 true다. agents.js:18도 같은 조건이고 events.js의 정기 갱신은 loadPeerAgents를 호출하지 않는다. [추론: 두 PC 미실행] 상대 아이콘을 owl로 받은 뒤 상대가 panda로 저장해도 대화를 다시 열거나 에이전트 목록으로 이동해도 owl이 남는다. 특히 relay_agent가 있는 대화는 wantNames도 false여서 첫 조회가 오프라인으로 실패하면 복구 후 재진입해도 로봇에 고정된다. 마지막 성공값을 유지하라는 설계는 충족하지만 A6의 실제 상대 아이콘 표시가 복구·변경 경로에서 깨지며 E6·E7의 최초 조회/순수 함수 시험은 이를 잡지 못한다.
  Recommendation: 조회 중 상태와 성공·실패 캐시를 구분하고, 화면 재진입 또는 유효기간·변경 신호로 성공 캐시를 갱신하며 null 실패는 제한된 재시도를 허용한다. 실패 중에는 마지막 성공 아이콘을 유지하고, 성공 후 아이콘 변경 및 실패→온라인 복구를 일반/자동 왕복 대화에서 검증한다.

Next steps:
- 두 캐시 경로를 고친 뒤 E8에서 아이콘만 변경한 경우와 최초 조회 실패 후 복구를 포함해 두 PC 표시를 확인한다.
- 고정 revision의 eval.md는 E10이 FAIL(rc=101)이고 CHECK도 보정 전 명령이므로, 전달된 재실행 결과와 평가 원장을 대조해 최종 증거를 정합화한다.
```

판정 · 조치:
- 지적 1(에이전트 응답 목록 서명에 아이콘 없음) — **사실**(`sidebar.js` `renderAgentConvs` 서명 `[a.name, a.color]`). 서명에 `a.icon`. 회귀 = `ux_literals` 서명 literal(고치기 전 코드에는 없어 실패).
  DOM 재진입 시험은 이 저장소의 웹 시험이 DOM 없는 `logic/` 만 다뤄 쓰지 않음.
- 지적 2(상대 아이콘 목록이 한 번 받으면 · 못 받으면 고정) — **사실**. `logic/agent.js` `peerAgentsDue`(묻지 않음 = 예 · 묻는 중 = 아니오 · 받은 지 `PEER_AGENTS_TTL_MS` 60초 · 못 받은 지 `PEER_AGENTS_RETRY_MS` 10초) ·
  `wantsPeerIcons`, `state.peerAgentsAt`(마지막 답 시각 — `loadPeerAgents`). 대화 열기 · 5초 새로 고침(`openConversation`)과 등록된 에이전트 화면 열기가 기한이 지나면 다시 묻는다(못 받아도 지난 아이콘은 남음).
  회귀 = `view.test.mjs` `agent_icon` 경계 시험(TTL · RETRY 정확값과 −1ms) · `ux_literals` 호출 literal.
- Next steps 2(고정 revision 의 eval.md) — **오탐**: 그 revision 뒤 E10 CHECK 보정 · 재측정을 커밋했다(`c9cc6fa` 의 원장은 보정 전 초안, 지금 원장은 E1 ~ E7 · E9 ~ E11 충족).
- 문서: web-ui 매뉴얼(다시 묻기 규칙).

## 적대적 평가 — 라운드 2/2

평가자: Orca 가 새로 띄운 Codex(`worker-start --agent codex --model gpt-6.1-sol --effort high`, 작업 폴더 `D:/dev/git/project/coworkAgent` — 대상 저장소 밖, `git -C` 로 읽기만).
Run `run_807813af270f` · Task `task_c4e82845cbd1` · Dispatch `ctx_2f8c64d61955` · 터미널 `term_5b9737a4-35d1-4c38-9f1a-4b3ff00dc5c1`. 요청문이 입력창에 붙기만 하고 제출되지 않아(`turn_start_unobserved`) 사용자가 제출한 뒤 실행.
범위 `5d5863f..81e69b8`(self-collect, 같은 base), 메타 `요청 1z-21.agent-icon · revision 81e69b8 · 라운드 2/2`. 리뷰 전후 `git status` 깨끗 · HEAD `81e69b8` 그대로. 리뷰어 Dispatch `worker-release` 로 정리.

```text
# Codex Adversarial Review

Target: branch diff against 5d5863f
Verdict: needs-attention

라운드 2/2: A3·A6 검색 아이콘 누락과 결정 6 바탕색 갱신 결함으로 출하 보류. R1의 서명·TTL/RETRY 조치는 코드에서 확인했으나 E8은 미실시이며, 이번 검토도 고정 범위 읽기만 수행했다.

Findings:
- [medium] 말풍선 렌더 서명에 에이전트 바탕색도 포함해야 한다 (crates/app/web/js/conv.js:467-468, confidence 0.95)
  [확인] messageEl(:236)은 내 에이전트의 color로 아바타 클래스를 만들지만, messagesSig는 아이콘 열쇠만 추가하고 해당 color를 포함하지 않는다. openConversation(:499~533)은 같은 대화의 DOM을 유지하며 서명이 달라야 다시 그린다. [추론: 화면 미실행] 에이전트 답이 있는 대화를 연 뒤 설정에서 동물은 그대로 두고 아이콘 색만 저장하고 같은 날 같은 대화로 돌아오면, 설정·타일은 새 색인데 말풍선은 이전 색으로 남는다. 5초 조회도 같은 서명을 만들므로 메시지 등 다른 값이 바뀌기 전에는 고쳐지지 않는다. 결정 6의 고른 바탕색이 표시 위치마다 달라지는 회귀다.
  Recommendation: 각 에이전트 말풍선에 실제 사용하는 아이콘과 정규화한 바탕색을 함께 서명에 포함한다. 대화 최초 렌더 → 색만 저장 → 같은 대화 재진입 순서에서 메시지 변경 없이 아바타 클래스가 바뀌는지 검증한다.
- [medium] 검색에서도 상대 아이콘 목록을 조회·갱신해야 한다 (crates/app/web/js/search.js:43-45, confidence 0.94)
  [확인] 이 분기는 peerAgentIcons만 읽는다. 이 Map을 채우는 곳은 rail.js:220뿐이고, runSearch는 /api/search만 조회하며 그 응답에는 에이전트 name·owner만 있다(activity.rs:81). 검색에는 목록 조회·TTL 검사·목록 도착 후 재렌더 경로가 없다. [추론: 두 PC 화면 미실행] 기존 out 대화가 있는 앱을 새로 켜고 온라인 상대의 에이전트를 바로 검색하면, 상대가 지정한 동물 대신 로봇이 계속 나온다. 이미 받은 캐시도 검색만 이용하면 갱신되지 않는다. 결정 2·A3·A6의 검색 타일 표시가 다른 화면 방문 여부에 의존하며, E7의 순수 함수 시험은 이 경로를 검사하지 않는다.
  Recommendation: 검색 결과의 상대 owner별로 peerAgentsDue를 적용해 목록을 조회하고, 응답 후 현재 검색 ticket이 유효할 때 결과를 다시 그린다. 실패 시 마지막 성공 아이콘을 유지하며 빈 캐시의 온라인 검색과 만료된 캐시의 변경 반영을 검증한다.

Next steps:
- 두 표시 경로를 수정하고, E8에서 빈 캐시의 상대 검색·상대 아이콘 변경·색만 저장 후 같은 대화 재진입을 확인한다.
- 81e69b8 이후 변경까지 포함한 평가 근거를 남긴다. 이번 검토에서는 빌드·시험을 실행하지 않았으며 E10의 ACL 환경 제외와 E8 미실시는 검증 한계로 유지한다.
- 라운드 2/2로 종료하며 추가 리뷰는 시작하지 않는다.
```

판정 · 조치(라운드 상한 — 수정 뒤 재리뷰 없음, 남은 한계는 `## 미조치 지적`):
- 지적 1(말풍선 서명에 바탕 색 없음) — **사실**. `messagesSig` 의 말풍선 항목 = `[아이콘, 내 에이전트면 정규화한 바탕 색]`. 회귀 = `ux_literals` 서명 literal. DOM 재진입 시험은 웹 시험이 DOM 없는 `logic/` 만 다뤄 쓰지 않음.
- 지적 2(검색이 상대 아이콘 목록을 묻지 않음) — **사실**. `runSearch` 가 결과의 상대 주인마다 `peerAgentsDue` 면 `loadPeerAgents` · 오면 같은 검색(`searchAsk` ticket)일 때 `renderSearch` 로 다시 그림(못 받으면 지난 아이콘 · 로봇).
  회귀 = `ux_literals` 호출 literal · 실 화면(격리 데이터 · 디버그 빌드) 검색 상자에 내 에이전트 아이콘 · 콘솔 오류 0. 빈 캐시 상대 검색은 두 PC 가 필요해 E8(19 인수)로.
- Next steps 2 — 라운드 2 수정 뒤 평가 원장을 다시 잰다(아래 측정 커밋).
- 문서: web-ui 매뉴얼(검색 다시 묻기 · 말풍선 서명).
- 상한 뒤 자체 점검(리뷰 아님) — 라운드 1 수정의 다시 묻기가 `loadPeerAgents` 시작에서 이름 목록을 `undefined`(실패 `null`)로 지워 열린 대화 · 등록된 에이전트 화면의 멘션 후보 · 줄이 60초마다 비거나
  "받지 못함" 으로 바뀌는 회귀(plan "바뀌면 안 되는 것" — `names` 소비 5곳) — **사실**. 받아 둔 목록은 다시 묻는 동안 · 못 받아도 유지(`logic/agent.js` `peerAgentsNext`), 겹쳐 묻기는 `state.peerAgentsBusy`.
  회귀 = `view.test.mjs` `agent_icon` 시험(다시 물어도 목록 유지 · 처음 · 실패 뒤는 묻는 중 · 받지 못함).

## 미조치 지적

| 지적 | 판단 | 사유 |
| --- | --- | --- |
| E8 · R2 Next steps 1 — 두 PC 실화면(상대 화면의 내 아이콘 · 빈 캐시 상대 검색 · 상대가 바꾼 아이콘 60초 안 반영 · 오프라인 뒤 복구 · 색만 바꾼 뒤 같은 대화 재진입) 미확인, 라운드 2 수정은 재리뷰 없이 literal 시험만 | 사실 | 조건 대기 — 19 인수 TC(D28), 이 PC 몫은 격리 실행 스크린샷 |
| R2 Next steps 2 — E10 이 `an-core hardening existing_and_new_children_follow_root` 를 건너뜀(`%TEMP%` 상속 ACL `CodexSandboxUsers`) | 사실 | 조건 대기 — 그 ACL 이 없는 PC 에서 전체 시험 통과 확인 |
