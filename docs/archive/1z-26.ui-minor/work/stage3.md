# stage3 — 웹: 대화 화면

## 목표

plan "stage 3" — 개요 페어링 해제 상대 삭제 · 사이드바 줄 머리 AI 캐릭터 · 대화 글자색(메뉴 · 표시) · 세부정보 순서 / 진행 접힘 · 머리 북마크 / 요청 목록 · 머리 사람 아이콘 제거(E3 · E4).

## 산출 파일

- `web/js/logic/conv.js`(`headKindIcon` · `TITLE_COLORS` · `titleColorClass` · `rowHead`) · `logic/message.js`(`stepNow`) · `logic/request.js`(`headList`) · `logic/peer.js`(`forgetAsk`)
- `web/js/conv.js`(머리: 보낸 대화 유형 아이콘 없음 · 제목 글자색 · '요청 n') · `js/detail.js`(머리 북마크 / 요청 떠 있는 목록 · 진행 요약 · 이 PC 실행은 진행을 펼쳤을 때만 읽음) · `js/events.js`(같은 조건)
- `web/js/sidebar.js`(줄 머리 = `rowHead` 캐릭터 · 글자색 · 보낸 대화 상대 에이전트 목록 요청 · 서명에 아이콘, `convItem` 의 `sideList` 인자 삭제) · `js/rail.js`(상대 에이전트 목록을 받으면 사이드바 · 즐겨찾기 다시 그림)
- `web/js/home.js`(개요 목록 · 미리보기 페어링 해제 절 머리 '삭제' → 확인 → `POST /api/peers/{id}/forget`, 목록 글자색) · `js/conv-menu.js`(펼치는 항목 `expandable` 로 묶음 · '글자색 ▸' 기본 + 여섯)
- `web/index.html`(머리 `req_btn` · 세부정보 절 순서 · `<details id="detail_progress">`) · `app.css`(글자색 토큰 `--tc-*` · `--dark-tc-*` · `.tc-*`, 진행 접힘, 머리 목록 줄)
- 시험: `web/minor.test.mjs`(+7) · `tests/ux_literals.rs`(1z-26 literal 18 · ABSENT 2 · 바뀐 `convItem` literal 4 · 글자색 대비 72 경우)

## 설계 결정

- 글자색은 아이콘 색 값이 아니라 글자용 토큰(`--tc-*`) — 라이트는 아이콘 색 그대로(바탕 여섯에 4.5:1 이상), 다크는 밝힌 값. `.rows .meta strong`(개요 목록 강조 글자색 규칙)보다 세게 함께 적는다.
- 줄 머리 캐릭터는 사이드바 · 즐겨찾기 · 에이전트 응답 줄 모두 같은 함수(`rowHead`) — 받은 대화는 원래 에이전트 응답 줄의 타일과 같다. 보낸 대화의 상대 에이전트 색은 상대가 보내지 않아 기본 색 + 그 아이콘(말풍선 얼굴과 같음).
- 상대 에이전트 목록은 보이는 보낸 대화의 페어링 상대만, `peerAgentsDue`(받음 60초 · 못 받음 10초) 로 묻는다.
- 진행 요약 = 진행 중 · 실패 단계, 없으면 마지막 단계(다 끝남). 펼침 상태는 저장하지 않는다(처음 접힘).
- 머리 목록 고르기는 기존 `#c/{대화}/m/{글}` 경로(스크롤 · 잠깐 강조 · 진행이 그 요청으로)를 쓴다.
- 개요 '삭제' 는 상대 행이 없는 절(화면 '페어링 해제')만, 서버도 상대 행이 있으면 409.

## plan 과 다른 점

- 글자색 적용 범위: 결정 8 의 '개요 목록' 은 목록 보기만(미리보기 카드 제목은 그대로).

## 테스트 결과

- E3 `node --test --test-reporter=tap crates/app/web/minor.test.mjs` → 8 pass · 0 fail(웹 전체 `# pass 207` `# fail 0`)
- E4 `cargo test -p coworkagent-app --test ux_literals --test css_tokens` → `ok. 5 passed` · `ok. 3 passed`
- E7 `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` → 실패 0(첫 실행 `LNK1104` 링크 잠김 — 재실행 통과)
- clippy 경고 0 · `tools/check_code_tidy.py` PASS · `tools/check_crates.py` violations=0

## 다음 단계

stage 4 — 버전 1.4.12 · 사용자 가이드 · 매뉴얼 · gate · 적대적 평가 · 실 화면(E9 — 사용자).
