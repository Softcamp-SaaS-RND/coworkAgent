# stage4 — 문서 · 버전

## 목표

[plan](../plan.md) stage 4 — 매뉴얼 · PRODUCT · README · 버전 1.4.6.

## 산출 파일

- [user-guide.md](../../../manual/user/user-guide.md) — 에이전트 표 '아이콘' 줄 · 아이콘 색 = 바탕 색 · 상세 저장 문장.
- [an_core.md](../../../manual/dev/an_core.md) — `ICONS` · `icon` · `set_icon` · `pick_icon` · `clean_remote_icons` · 스키마 31.
- [an_app.md](../../../manual/dev/an_app.md) — 등록 · PATCH `icon`, `/api/peers/{id}/agents` = `{names, icons}`, `/agent-icons/`.
- [an_net.md](../../../manual/dev/an_net.md) — `Agents{names, icons?}`.
- [web-ui.md](../../../manual/dev/web-ui.md) — 아이콘 파일 · 에이전트 얼굴 · 말풍선 규칙 · 등록 폼 · 상세 격자 · 검색 칩.
- `PRODUCT.md` — '에이전트 아이콘' 줄. `README.md` — 1.4.6 줄.
- `Cargo.toml` 4개 · `Cargo.lock` — 1.4.6.

## 설계 결정

- 버전 1.4.6(패치) — 스키마가 오르지만 이전 릴리스들도 스키마 변경을 패치로 냈다(1.4.5 = 스키마 30).

## 테스트 결과

- `W:\` 에서 `cargo test -p coworkagent-app` rc 0 · `check_ddd_docs.py` PASS · `tools/check_readme.py` ok.

## 다음 단계

구현 완료 — `check_gates.py` 로 평가 원장, 분리된 평가자(Codex) 적대적 평가.
