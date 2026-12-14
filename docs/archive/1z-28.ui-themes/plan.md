# plan — 1z-28.ui-themes

## 1. 목표
라이트 테마의 좌측 레일을 주변 밝은 화면에 어울리는 톤으로 개선하고, coworkAgent 디자인 시스템(Graphite · WCAG AA 4.5:1)에 맞는 추천 화면 테마 3종(`paper` · `slate` · `sage`)을 추가한다. 총 5종(`light` · `dark` · `paper` · `slate` · `sage`)의 테마를 백엔드 설정 검증 · 웹UI 적용 · CSS 토큰 · 자동 대비 테스트까지 일관되게 구축한다.

## 2. 닿는 곳 실측 (호출자 · 테스트 · 출력 소비처)

### 변경 대상
| 파일:줄 | 역할 | 변경 내용 |
|---|---|---|
| `crates/core/src/run_opts.rs:14-16, 181-186` | `THEME_KEY`, `THEMES`, `theme()` | `THEMES`를 `["light", "dark", "paper", "slate", "sage"]` 5종으로 확장(`THEMES[0]` = `"light"` 기본값 유지). 단위 테스트 `theme_rules` 추가 |
| `crates/app/src/notify.rs:285-291` | `PUT /api/settings` `ui_theme` 검증 | 에러 문구를 `format!("ui_theme 은 {}", run_opts::THEMES.join(" · "))`로 동적 생성 |
| `crates/app/web/js/logic/settings.js:68-71` | 순수 설정 상수/로직 | `THEMES = ["light", "dark", "paper", "slate", "sage"]` 및 `resolveTheme(theme)`(목록 밖이면 `"light"`) 추가 |
| `crates/app/web/js/shell.js:54-56` | `applyTheme(theme)` | `theme === "dark" ? "dark" : "light"` 하드코딩을 `resolveTheme(theme)` 호출로 교체 |
| `crates/app/web/index.html:431-434` | `설정 → 화면 → 테마` `<select id="ui_theme">` | 5종 옵션(`light` · `dark` · `paper` · `slate` · `sage`) 배치(`light` 첫 번째) |
| `crates/app/web/app.css:1-219` | 첫 `:root` 토큰 & `[data-theme]` 블록 | ① 새 레일 토큰 4개(`--rail-surface` · `--rail-active` · `--rail-border` · `--rail-outline`) 선언 ② 라이트 레일 밝은 톤으로 교체 ③ `dark`에 새 레일 토큰 매핑(기존 외형 불변) ④ `paper` · `slate` · `sage` 토큰 및 `:root[data-theme="..."]` 블록 3개 추가 |
| `crates/app/web/app.css:884, 895, 1193, 1196, 1253-1254, 1261` | 레일 선택 이름 · 넓은 화면 레일 테두리 · 흰 타일 아이콘 · 내장 그림 테두리 · 필터 펼침/바탕 | `--on-dark` → `--rail-active`(선택 타일 이름 · 레일 흰 타일 아이콘 · 열린 필터), `--on-dark` → `--rail-outline`(내장 그림 `drop-shadow`), `#rail` 넓은 화면 `border: 1px solid var(--rail-border)`, `.rail-folder-body` `background: var(--rail-surface)` |
| `crates/app/tests/ux_api.rs:439-461` | `theme_setting_persists` | 5종 테마 저장 · 재접속 복원 · 목록 밖(`"blue"`) 400 검증으로 확장 |
| `crates/app/tests/ux_literals.rs:531, 1038-1114` | 리터럴 검증 & `token_contrast()` | 531줄 `#rail .tile-shape .tile-img` 리터럴을 `var(--rail-outline)`으로 갱신 + 새 레일 리터럴 등록; `token_contrast()`를 5종 테마 × 40쌍(`rail-text`/`rail-active` vs `rail`/`rail-surface` 포함) + 카드 테두리 + 말풍선 + 대화 글자색 전수 검증으로 확장 |
| `crates/app/web/view.test.mjs` | JS 순수 로직 · HTML/CSS 계약 시험 | `THEMES` · `resolveTheme` 단위 테스트 + `index.html` 5종 옵션 · `app.css` 5종 테마 블록 검증 추가 |
| `crates/{core,net,agent,app}/Cargo.toml:3` | 크레이트 버전 | `1.4.12` → `1.4.13` |
| `docs/manual/dev/web-ui.md:330-347` | 디자인 토큰 · 레일 규칙 문서 | 종결 시 5종 테마 및 밝은 레일 토큰 규칙 반영 |

### 바뀌면 안 되는 경로 및 현재 값 (회귀 방지 대상)
- **기본 테마**: `index.html:2` `<html lang="ko" data-theme="light">`, `run_opts::theme()` DB 미저장/잘못된 값일 때 `"light"`, `ux_api.rs:2032` `s["ui_theme"] == "light"`.
- **다크 테마 외형**: `app.css:69-118` 기존 `--dark-*` 값 전체 무변경(`--dark-bg: #111113`, `--dark-rail: #0C0C0E`, `--dark-accent: #6FB3AC` 등). 새 레일 토큰은 기존 다크 값 그대로 매핑(`--dark-rail-surface: #26262A`, `--dark-rail-active: #FFFFFF`, `--dark-rail-border: #0C0C0E`, `--dark-rail-outline: #FFFFFF`).
- **'나' 타일 흑연 기본 색**: `app.css:37` `--rail-2: #27272A`, `app.css:326` `.rail-btn.me { background: var(--rail-2); }`, `app.css:879` `.tile-shape.me-tile { background: var(--rail-2); color: var(--on-dark); }` (`ux_literals.rs:540`), `app.css:1186` `.swatch.rail-2`, `app.css:1256` `.folder-edit` (`background: var(--rail-2); color: var(--on-dark);`).
- **레일 폭 · 끌기 · 접힘**: `app.css:144-145, 264, 267, 886-891`, `js/shell.js:59-74`, `js/settings/prefs.js:53-56, 72-98` (저장/실패 복구 흐름).
- **에이전트/타일 6색 + 흰 아이콘**: `app.css:42-47, 63` `--peer-1` ~ `--peer-5`, `--agent-tile`, `--on-dark: #FFFFFF` (5종 테마 공통).
- **첫 `:root` 리터럴 규약**: `crates/app/tests/css_tokens.rs` — 첫 `:root { ... }` 블록 밖에서 색·크기·간격 리터럴 0건, 모든 `var(--...)` 선언 존재.

## 3. 디자인 토큰 설계 (5종 테마 · WCAG AA 4.5:1 사전 검증 완료)

### 새 레일 전용 토큰 (첫 `:root` 선언 및 `[data-theme]` 대입)
| 토큰 | 역할 | `light` | `dark` | `paper` | `slate` | `sage` |
|---|---|---|---|---|---|---|
| `--rail` | 레일 배경 | `#EAEBEF` | `#0C0C0E` | `#EAE3D5` | `#0B1120` | `#E2EBE7` |
| `--rail-surface` | 펼친 필터 폴더 상자(`.rail-folder-body`) | `#DFDFE5` | `#26262A` | `#DFD6C5` | `#1E2B42` | `#D5E2DC` |
| `--rail-text` | 레일 기본 글자 · 아이콘 · 구분선 | `#52525B` | `#A1A1AA` | `#514A40` | `#9AB0CA` | `#41554C` |
| `--rail-active` | 선택된 타일 이름 · 열린 필터 · 레일 흰 타일 아이콘 | `#18181B` | `#FFFFFF` | `#231F1A` | `#F1F5F9` | `#16241E` |
| `--rail-border` | 넓은 화면 레일 1px 판 테두리 | `#E4E4E7` | `#0C0C0E` | `#DDD6C7` | `#2B3B56` | `#D3DFD9` |
| `--rail-outline` | 레일 위 내장 그림(`drop-shadow`) 1px 윤곽 | `#D4D4D8` | `#FFFFFF` | `#C8BFAE` | `#E2E8F0` | `#B8C9C1` |

### 추가 3종 테마 핵심 팔레트 (`color-scheme` 포함)
1. **`paper` (페이퍼 — 따뜻한 종이 톤, `color-scheme: light`)**:
   - 면: `bg/sidebar #F5F1E8` · `topbar #FDFBF7` · `surface #FFFEFA` · `surface-2 #EDE7DB` · `subtle #F1ECE1` · `border #DDD6C7` · `border-strong #C8BFAE`
   - 글자/주단추: `text #231F1A` · `muted #575046` · `faint #645C51` · `primary #332B23` · `primary-hover #473D32` · `on-primary #FDFBF7`
   - 강조(테라코타): `accent #8F4428` · `accent-hover #75361E` · `accent-soft #F3E5DC` · `on-accent #FFFFFF`
   - 상태: `run #78531D` · `ok #366A47` · `danger #A33D33` · `danger-soft #F6E4E1` · `on-danger #FFFFFF` · `wait #645C51`
   - 레일/아바타/카드/말풍선/대화글자색: 위 표 + 따뜻한 톤으로 조율된 `own-*`, `tc-*`, `card-mine #455E7A`, `avatar-bg #E3DCCE`, `avatar-text #3E372F`, `sent/recv #3E372F` on `#F1ECE1`, `shadow rgba(35,31,26,.10)`
2. **`slate` (슬레이트 — 차분한 블루 다크, `color-scheme: dark`)**:
   - 면: `bg/sidebar #0F172A` · `topbar #0B1120` · `surface #162033` · `surface-2 #22304A` · `subtle #1B2840` · `border #2B3B56` · `border-strong #3E5273`
   - 글자/주단추: `text #E2E8F0` · `muted #9DB2CC` · `faint #93A8C3` · `primary #E2E8F0` · `primary-hover #CBD5E1` · `on-primary #0F172A`
   - 강조(스카이 블루): `accent #7CC4FA` · `accent-hover #9AD3FC` · `accent-soft #1B3048` · `on-accent #091624`
   - 상태: `run #E5BC6E` · `ok #7FC89D` · `danger #F29A8F` · `danger-soft #3B2027` · `on-danger #1B0A0A` · `wait #93A8C3`
   - 레일/아바타/카드/말풍선/대화글자색: 위 표 + 딥 슬레이트 톤 `own-*`, `tc-*`, `card-mine #8CB0D8`, `avatar-bg #273650`, `avatar-text #CBD5E1`, `sent/recv #CBD5E1` on `#1B2840`, `shadow rgba(0,0,0,.45)`
3. **`sage` (세이지 — 은은한 그린 톤, `color-scheme: light`)**:
   - 면: `bg/sidebar #F1F5F3` · `topbar #FBFCFB` · `surface #FCFEFD` · `surface-2 #E4ECE8` · `subtle #EAF0ED` · `border #D3DFD9` · `border-strong #B8C9C1`
   - 글자/주단추: `text #16241E` · `muted #455A51` · `faint #50665D` · `primary #1F352C` · `primary-hover #2E4B3F` · `on-primary #F8FBFA`
   - 강조(포레스트 세이지): `accent #256347` · `accent-hover #1E523A` · `accent-soft #DCECE4` · `on-accent #FFFFFF`
   - 상태: `run #785A20` · `ok #296946` · `danger #A04037` · `danger-soft #F5E6E4` · `on-danger #FFFFFF` · `wait #50665D`
   - 레일/아바타/카드/말풍선/대화글자색: 위 표 + 세이지 톤 `own-*`, `tc-*`, `card-mine #425D7A`, `avatar-bg #D6E2DC`, `avatar-text #2D4038`, `sent/recv #31453D` on `#EAF0ED`, `shadow rgba(22,36,30,.10)`

> **주의**: `app.css` 첫 `:root`에 `--paper-*`, `--slate-*`, `--sage-*` 리터럴을 선언하고, 각 `:root[data-theme="..."]` 블록에서는 `var(--...)` 대입과 `color-scheme`만 적어 `css_tokens.rs`를 통과시킨다. `app.css` 주석에 결정 이력 표식(Task 번호 · 날짜 등)을 넣지 않는다(`tools/check_code_tidy.py`).

### `<select id="ui_theme">` 옵션 구성 (`crates/app/web/index.html`)
```html
<select id="ui_theme">
  <option value="light">라이트</option>
  <option value="dark">다크</option>
  <option value="paper">페이퍼 — 따뜻한 종이 톤</option>
  <option value="slate">슬레이트 — 차분한 블루 다크</option>
  <option value="sage">세이지 — 은은한 그린 톤</option>
</select>
```

## 4. Stage 분할

### Stage 1: 백엔드 테마 확장 · 웹UI 로직 · 설정 옵션 · 버전
- `crates/core/src/run_opts.rs`: `THEMES` 5종 확장 + `theme_rules` 단위 테스트
- `crates/app/src/notify.rs`: `ui_theme` 오류 문구를 `run_opts::THEMES`에서 생성
- `crates/app/web/js/logic/settings.js`: `THEMES` · `resolveTheme` 추가
- `crates/app/web/js/shell.js`: `applyTheme`이 `resolveTheme` 사용
- `crates/app/web/index.html`: `<select id="ui_theme">` 5종 옵션 반영
- `crates/app/tests/ux_api.rs`: `theme_setting_persists` 5종 저장 · 복원 · 잘못된 값 400 테스트 확장
- `crates/{core,net,agent,app}/Cargo.toml`: 버전 `1.4.13`
- 검증: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `node --test`, `tools/check_code_tidy.py`

### Stage 2: 라이트 레일 개선 · 3종 테마 CSS 토큰 · 전수 대비/리터럴 테스트
- `crates/app/web/app.css`:
  - 새 레일 토큰(`--rail-surface` · `--rail-active` · `--rail-border` · `--rail-outline`) 선언 및 레일 선택자 연결
  - 라이트 레일을 밝은 톤(`#EAEBEF`)으로 개선, 다크 레일 기존 외형 유지
  - `paper` · `slate` · `sage` 토큰 선언 및 `:root[data-theme="..."]` 블록 3개 추가
- `crates/app/tests/ux_literals.rs`:
  - `token_contrast()`를 5종 테마 전수(레일 `rail-text`/`rail-active` vs `rail`/`rail-surface` 포함) 검증으로 확장
  - `#rail .tile-shape .tile-img` 리터럴 갱신 및 밝은 레일/테마 핵심 리터럴 등록
- `crates/app/web/view.test.mjs`:
  - `THEMES` · `resolveTheme` 단위 테스트 + `index.html` 옵션 · `app.css` 5종 테마 블록 검증
- 검증: 전 검증 명령 통과 + 실 화면(브라우저)에서 5종 테마 · 밝은 레일 시각 확인

## 평가 항목

- [ ] E1: A1·A2·A3·A4 전체 Rust 워크스페이스 테스트가 통과한다
  CHECK: cargo test --workspace
  EXPECT: test result: ok.
  EVIDENCE: pending

- [ ] E2: A2·A4 5종 테마 저장 · 재접속 복원 · 잘못된 값 400 · 기본값 light 유지가 단위/API 테스트로 검증된다
  CHECK: cargo test -p an-core run_opts::tests::theme_rules && cargo test -p coworkagent-app --test ux_api theme_setting_persists
  EXPECT: 1 passed; 0 failed
  EVIDENCE: pending

- [ ] E3: A1·A3 5종 테마 전수 WCAG 4.5:1(카드 테두리 3.0:1) 대비 및 CSS 첫 :root 리터럴 규약을 통과한다
  CHECK: cargo test -p coworkagent-app --test css_tokens && cargo test -p coworkagent-app --test ux_literals token_contrast
  EXPECT: 1 passed; 0 failed
  EVIDENCE: pending

- [ ] E4: A1·A2·A4 웹UI 화면 로직(THEMES · resolveTheme · 5종 옵션 · CSS 블록 · 레일 폭 회귀) 단위 테스트가 실패 0건으로 통과한다
  CHECK: node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: # fail 0
  EVIDENCE: pending

- [ ] E5: A1·A4 라이트 레일이 밝은 톤으로 개선되고 다크 테마 기존 토큰과 '나' 타일 흑연 기본값이 변경되지 않았다
  CHECK: python -c "c=open('crates/app/web/app.css',encoding='utf-8').read();ok_light='--rail: #EAEBEF;' in c and '--rail-active: #18181B;' in c and '--rail-surface: #DFDFE5;' in c;ok_dark='--dark-rail: #0C0C0E;' in c and '--dark-bg: #111113;' in c and '--dark-accent: #6FB3AC;' in c;ok_me='--rail-2: #27272A;' in c and '--paper-rail-2: #27272A;' in c and '--slate-rail-2: #27272A;' in c and '--sage-rail-2: #27272A;' in c and '.tile-shape.me-tile { background: var(--rail-2); color: var(--on-dark); }' in c;print(f'light_rail={ok_light} dark_unchanged={ok_dark} me_tile={ok_me}')"
  EXPECT: light_rail=True dark_unchanged=True me_tile=True
  EVIDENCE: pending

- [ ] E6: A2 5종 테마 키(light · dark · paper · slate · sage)가 Rust · JS · HTML · CSS 네 계층에서 정확히 일치한다
  CHECK: python -c "import re;rs=open('crates/core/src/run_opts.rs',encoding='utf-8').read();js=open('crates/app/web/js/logic/settings.js',encoding='utf-8').read();html=open('crates/app/web/index.html',encoding='utf-8').read();css=open('crates/app/web/app.css',encoding='utf-8').read();want=['light','dark','paper','slate','sage'];m_rs=re.search(r'THEMES:\s*\[&str;\s*5\]\s*=\s*\[([^\]]+)\]',rs);rs_t=re.findall(r'\"([a-z]+)\"',m_rs.group(1)) if m_rs else [];m_js=re.search(r'export const THEMES\s*=\s*\[([^\]]+)\]',js);js_t=re.findall(r'\"([a-z]+)\"',m_js.group(1)) if m_js else [];m_sel=re.search(r'id=\"ui_theme\"[^>]*>(.*?)</select>',html,re.S);ht_t=re.findall(r'value=\"([a-z]+)\"',m_sel.group(1)) if m_sel else [];cs_t=['light']+re.findall(r':root\[data-theme=\"([a-z]+)\"\]',css);print(f'rs={rs_t==want} js={js_t==want} html={ht_t==want} css={cs_t==want}')"
  EXPECT: rs=True js=True html=True css=True
  EVIDENCE: pending

- [ ] E7: A4 clippy 경고 0 · 코드 정리 · 크레이트 의존 경계 · 4개 크레이트 버전 1.4.13 일치가 통과한다
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && python -c "fs=['crates/core/Cargo.toml','crates/net/Cargo.toml','crates/agent/Cargo.toml','crates/app/Cargo.toml'];ok=sum('version = \"1.4.13\"' in open(f,encoding='utf-8').read() for f in fs);print(f'crates={len(fs)} v1413={ok}')"
  EXPECT: crates=4 v1413=4
  EVIDENCE: pending

- [ ] E8: A1·A2 실 화면 수동 확인 — 5종 테마 전환 시 라이트 · 페이퍼 · 세이지 레일 가독성(타일 · 선택 이름 · 필터 펼침 · 상태 점 · 테두리)과 다크 · 슬레이트 표시 및 새로 고침 후 테마 유지
  EVIDENCE: pending
