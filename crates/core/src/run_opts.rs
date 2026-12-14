//! `claude -p` 실행 옵션(model · effort) · 그룹 이름 · 표시 이름 · 대화 제목 · 타일 아이콘 · 화면 설정(테마 · 사이드바 폭) —
//! 값 검증과 기본값의 단일 지점.
use crate::{peers::Peer, settings};
use rusqlite::Connection;

pub const DEFAULT_MODEL: &str = "sonnet";
pub const DEFAULT_EFFORT: &str = "high";
/// 고를 수 있는 모델 — Claude Code 별칭(웹UI 드롭다운과 같다).
pub const MODELS: [&str; 3] = ["opus", "sonnet", "haiku"];
/// `claude --effort <level>` 이 받는 값(2.1.296 `--help`).
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
pub const MODEL_KEY: &str = "claude_model";
pub const EFFORT_KEY: &str = "claude_effort";
/// 화면 테마 — `light`(기본) · `dark` · `paper` · `slate` · `sage`.
pub const THEME_KEY: &str = "ui_theme";
pub const THEMES: [&str; 5] = ["light", "dark", "paper", "slate", "sage"];
/// 레일 타일 순서 — `peers_first`(기본, 상대 → 그룹) · `groups_first`.
pub const RAIL_ORDER_KEY: &str = "ui_rail_order";
pub const RAIL_ORDERS: [&str; 2] = ["peers_first", "groups_first"];
/// 레일 타일 크기 — `small`(기본, 작은 아이콘 + 오른쪽 이름 한 줄) · `normal`(아이콘 + 아래 이름).
pub const TILE_SIZE_KEY: &str = "ui_tile_size";
/// 주고받은 메시지 보기 기간(주) — 1 ~ [`PEER_WEEKS_MAX`], 없으면 [`PEER_WEEKS_DEFAULT`].
pub const PEER_WEEKS_KEY: &str = "ui_peer_weeks";
pub const PEER_WEEKS_DEFAULT: i64 = 4;
pub const PEER_WEEKS_MAX: i64 = 12;
pub const TILE_SIZES: [&str; 2] = ["small", "normal"];
/// 화면 시각 날짜 표시방식 — `md`(기본, `M.D HH:MM`) · `relative`(오늘 · 어제) · `ymd`(`YYYY-MM-DD HH:MM`) · `time`(`HH:MM`). 그리는 것은 웹UI.
pub const DATE_FORMAT_KEY: &str = "ui_date_format";
pub const DATE_FORMATS: [&str; 4] = ["md", "relative", "ymd", "time"];
/// 개요 보기 — `preview`(기본, 상대별 작은 대화 창) · `list`(상대별 접는 절).
pub const HOME_VIEW_KEY: &str = "ui_home_view";
pub const HOME_VIEWS: [&str; 2] = ["preview", "list"];
/// 개요 미리보기 카드 본문 배율(%) — 첫 값이 기본(지금 크기). 글자는 그대로, 말풍선 칸 높이 · 줄 수만.
pub const HOME_ZOOM_KEY: &str = "ui_home_zoom";
pub const HOME_ZOOMS: [i64; 5] = [100, 125, 150, 175, 200];
/// 그룹 이름 · 표시 이름(별칭) 최대 글자 수.
pub const MAX_GROUP_CHARS: usize = 32;
pub const MAX_ALIAS_CHARS: usize = 32;
/// 사용자가 붙인 대화 제목 최대 글자 수(붙이지 않으면 첫 사람 글 앞 [`crate::chat::TITLE_CHARS`] 자).
pub const MAX_TITLE_CHARS: usize = 100;
/// 타일 아이콘 — 웹UI 가 고른 그림을 줄여 만든 PNG data URL 만(PNG 서명의 base64 로 시작), 이 글자 수까지.
pub const ICON_PREFIX: &str = "data:image/png;base64,iVBORw0KGgo";
pub const MAX_ICON_CHARS: usize = 65_536;
/// 타일 내장 그림 — 저장 값 `set:{열쇠}`, 그림은 실행 파일에 든 사람 캐릭터 `crates/app/web/tile-icons/{열쇠}.png`(얼굴 클로즈업 128px, 출처 `NOTICE.txt`). 이 PC 화면에만.
pub const TILE_ICON_PREFIX: &str = "set:";
pub const TILE_ICONS: [&str; 16] = [
    "user_01", "user_02", "user_03", "user_04", "user_05", "user_06", "user_07", "user_08", "user_09", "user_10", "user_11", "user_12", "user_13", "user_14", "user_15", "user_16",
];
/// 레일 폭(px, 넓은 화면) — 손잡이로 놓은 폭. 없으면 타일 크기의 기본 폭.
pub const RAIL_WIDTH_KEY: &str = "ui_rail_width";
pub const RAIL_WIDTHS: std::ops::RangeInclusive<i64> = 64..=360;
/// 사이드바(대화 목록) 폭(px).
pub const SIDE_WIDTH_KEY: &str = "ui_side_width";
pub const SIDE_WIDTHS: std::ops::RangeInclusive<i64> = 200..=560;
pub const DEFAULT_SIDE_WIDTH: i64 = 272;
/// 접은 절 — 웹UI 상대별 절 열쇠 `{화면}:{상대 id}`('내 에이전트' = `{화면}:me`)를 쉼표로 이은 한 값, 이 개수 · 글자 수까지.
pub const FOLDED_KEY: &str = "ui_folded";
pub const MAX_FOLDED: usize = 300;
pub const MAX_FOLD_CHARS: usize = 32;
/// '나' 타일 — 표시 이름 · 아이콘(빈 값 = 없음).
pub const ME_ALIAS_KEY: &str = "me_alias";
pub const ME_ICON_KEY: &str = "me_icon";
/// '나' 타일 색 — [`crate::agents::ICON_COLORS`] 중 하나, 빈 값 = 흑연(기본).
pub const ME_COLOR_KEY: &str = "me_color";
/// 스키마 29 가 있던 상대 · 그룹 행에 한 번 쓴 색 — [`crate::agents::ICON_COLORS`] 앞 여섯(흰색 빼고) 중 무작위 하나(SQL 식). 새 행은 흰색.
pub const TILE_COLOR_RANDOM: &str = "(CASE abs(random()) % 6 WHEN 0 THEN 'agent-tile' WHEN 1 THEN 'peer-1' WHEN 2 THEN 'peer-2' \
     WHEN 3 THEN 'peer-3' WHEN 4 THEN 'peer-4' ELSE 'peer-5' END)";

/// model — [`MODELS`] 중 하나.
pub fn valid_model(s: &str) -> bool {
    MODELS.contains(&s)
}

pub fn valid_effort(s: &str) -> bool {
    EFFORTS.contains(&s)
}

/// 사용자가 붙이는 짧은 이름 — 앞뒤 공백을 지우고 비면 `None`, `max` 자를 넘거나 제어 문자가 있으면 `Err`.
pub fn clean_label(s: &str, max: usize, what: &str) -> Result<Option<String>, String> {
    let s = s.trim();
    if s.chars().count() > max || s.chars().any(char::is_control) {
        return Err(format!("{what}은 {max}자까지, 제어 문자 없이"));
    }
    Ok((!s.is_empty()).then(|| s.to_string()))
}

pub fn clean_group(s: &str) -> Result<Option<String>, String> {
    clean_label(s, MAX_GROUP_CHARS, "그룹 이름")
}

/// 이 PC 에서 부르는 상대 · 내 표시 이름(타일 · 사이드바 머리 · 대화 목록).
pub fn clean_alias(s: &str) -> Result<Option<String>, String> {
    clean_label(s, MAX_ALIAS_CHARS, "표시 이름")
}

pub fn clean_title(s: &str) -> Result<Option<String>, String> {
    clean_label(s, MAX_TITLE_CHARS, "대화 제목")
}

/// 타일 내장 그림 하나 — 나 · 상대 · 그룹에 지금 가장 적게 쓰인 사람 캐릭터들 가운데 무작위(`set:{열쇠}`) — 세트 크기까지 겹치지 않는다.
pub fn pick_tile_icon(conn: &Connection) -> rusqlite::Result<String> {
    let mut used = [0i64; TILE_ICONS.len()];
    let mut count = |icon: &str| {
        if let Some(i) = icon.strip_prefix(TILE_ICON_PREFIX).and_then(|k| TILE_ICONS.iter().position(|t| *t == k)) {
            used[i] += 1;
        }
    };
    if let Some(i) = settings::get(conn, ME_ICON_KEY)? {
        count(&i);
    }
    for table in ["peers", "groups"] {
        let mut q = conn.prepare(&format!("SELECT icon FROM {table} WHERE icon IS NOT NULL"))?;
        for icon in q.query_map([], |r| r.get::<_, String>(0))? {
            count(&icon?);
        }
    }
    let least = used.iter().copied().min().unwrap_or(0);
    let free: Vec<&str> = TILE_ICONS.iter().zip(used).filter(|(_, n)| *n == least).map(|(k, _)| *k).collect();
    let i: i64 = conn.query_row("SELECT abs(random() % ?1)", [free.len() as i64], |r| r.get(0))?;
    Ok(format!("{TILE_ICON_PREFIX}{}", free[i as usize]))
}

/// 타일 아이콘 — 빈 문자열이면 `None`(지움), 내장 그림 `set:{열쇠}`([`TILE_ICONS`] 안) 또는 PNG data URL(서명 · base64 글자 · 길이)이 아니면 `Err`.
pub fn clean_icon(s: &str) -> Result<Option<String>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    if let Some(key) = s.strip_prefix(TILE_ICON_PREFIX) {
        return if TILE_ICONS.contains(&key) {
            Ok(Some(s.to_string()))
        } else {
            Err(format!("내장 그림은 {TILE_ICON_PREFIX}{{{}}}", TILE_ICONS.join(" · ")))
        };
    }
    let ok = s.len() <= MAX_ICON_CHARS
        && s.strip_prefix(ICON_PREFIX).is_some_and(|rest| {
            rest.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
        });
    if !ok {
        return Err(format!("아이콘은 PNG data URL({MAX_ICON_CHARS}자까지)"));
    }
    Ok(Some(s.to_string()))
}

/// 타일 색 — [`crate::agents::ICON_COLORS`] 중 하나(앞뒤 공백도 틀린 값), 아니면 `Err`.
pub fn clean_tile_color(s: &str) -> Result<String, String> {
    if crate::agents::ICON_COLORS.contains(&s) {
        return Ok(s.to_string());
    }
    Err(format!(
        "타일 색은 {} 중 하나",
        crate::agents::ICON_COLORS.join(" · ")
    ))
}

// 아래 설정 읽기는 없거나 틀린 값만 기본값으로 — DB 오류는 그대로 낸다(기본값을 성공처럼 내지 않는다).

/// 전역 기본값 — 설정에 없거나 틀린 값이면 [`DEFAULT_MODEL`] · [`DEFAULT_EFFORT`].
pub fn defaults(conn: &Connection) -> rusqlite::Result<(String, String)> {
    let model = settings::get(conn, MODEL_KEY)?.filter(|m| valid_model(m));
    let effort = settings::get(conn, EFFORT_KEY)?.filter(|e| valid_effort(e));
    Ok((
        model.unwrap_or_else(|| DEFAULT_MODEL.into()),
        effort.unwrap_or_else(|| DEFAULT_EFFORT.into()),
    ))
}

/// 실행 옵션 — 상대의 덮어쓰기(맞는 값만) → 전역 기본값.
pub fn resolve(conn: &Connection, peer: Option<&Peer>) -> rusqlite::Result<(String, String)> {
    let (model, effort) = defaults(conn)?;
    let pick = |own: Option<&String>, ok: fn(&str) -> bool, base: String| {
        own.filter(|v| ok(v)).cloned().unwrap_or(base)
    };
    Ok((
        pick(peer.and_then(|p| p.model.as_ref()), valid_model, model),
        pick(peer.and_then(|p| p.effort.as_ref()), valid_effort, effort),
    ))
}

/// 화면 테마 — 없거나 틀리면 `light`.
pub fn theme(conn: &Connection) -> rusqlite::Result<String> {
    Ok(settings::get(conn, THEME_KEY)?
        .filter(|t| THEMES.contains(&t.as_str()))
        .unwrap_or_else(|| THEMES[0].into()))
}

/// 레일 타일 크기 — 없거나 틀리면 `small`.
pub fn tile_size(conn: &Connection) -> rusqlite::Result<String> {
    Ok(settings::get(conn, TILE_SIZE_KEY)?
        .filter(|t| TILE_SIZES.contains(&t.as_str()))
        .unwrap_or_else(|| TILE_SIZES[0].into()))
}

/// 날짜 표시방식 — 없거나 틀리면 `md`.
pub fn date_format(conn: &Connection) -> rusqlite::Result<String> {
    Ok(settings::get(conn, DATE_FORMAT_KEY)?
        .filter(|t| DATE_FORMATS.contains(&t.as_str()))
        .unwrap_or_else(|| DATE_FORMATS[0].into()))
}

/// 개요 보기 — 없거나 틀리면 `preview`.
pub fn home_view(conn: &Connection) -> rusqlite::Result<String> {
    Ok(settings::get(conn, HOME_VIEW_KEY)?
        .filter(|t| HOME_VIEWS.contains(&t.as_str()))
        .unwrap_or_else(|| HOME_VIEWS[0].into()))
}

/// 개요 미리보기 배율(%) — 없거나 [`HOME_ZOOMS`] 밖이면 100.
pub fn home_zoom(conn: &Connection) -> rusqlite::Result<i64> {
    Ok(settings::get(conn, HOME_ZOOM_KEY)?
        .and_then(|v| v.parse().ok())
        .filter(|z| HOME_ZOOMS.contains(z))
        .unwrap_or(HOME_ZOOMS[0]))
}

/// 주고받은 메시지 보기 기간(주) — 없거나 1 ~ 12 밖이면 4.
pub fn peer_weeks(conn: &Connection) -> rusqlite::Result<i64> {
    Ok(settings::get(conn, PEER_WEEKS_KEY)?
        .and_then(|v| v.parse().ok())
        .filter(|w| (1..=PEER_WEEKS_MAX).contains(w))
        .unwrap_or(PEER_WEEKS_DEFAULT))
}

/// 레일 타일 순서 — 없거나 틀리면 `peers_first`.
pub fn rail_order(conn: &Connection) -> rusqlite::Result<String> {
    Ok(settings::get(conn, RAIL_ORDER_KEY)?
        .filter(|t| RAIL_ORDERS.contains(&t.as_str()))
        .unwrap_or_else(|| RAIL_ORDERS[0].into()))
}

/// 레일 폭 — 없거나 범위 밖이면 `None`(타일 크기 기본 폭).
pub fn rail_width(conn: &Connection) -> rusqlite::Result<Option<i64>> {
    Ok(settings::get(conn, RAIL_WIDTH_KEY)?
        .and_then(|v| v.parse().ok())
        .filter(|w| RAIL_WIDTHS.contains(w)))
}

/// 대화 이름 글자색 — 빈 값 = 기본(`None`), 아니면 [`crate::agents::ICON_COLORS`] 앞 여섯(흰색은 글자색이 아니다) 중 하나.
pub fn clean_title_color(s: &str) -> Result<Option<String>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    if crate::agents::ICON_COLORS[..6].contains(&s) {
        return Ok(Some(s.to_string()));
    }
    Err(format!("글자색은 빈 값 또는 {} 중 하나", crate::agents::ICON_COLORS[..6].join(" · ")))
}

/// 대화 메모 최대 글자 수(코드 포인트).
pub const MEMO_MAX: usize = 4000;

/// 대화 메모 — 공백뿐이면 지움(`None`), [`MEMO_MAX`] 자를 넘으면 거절. 글은 그대로(앞뒤 공백 · 줄바꿈 유지).
pub fn clean_memo(s: &str) -> Result<Option<String>, String> {
    if s.trim().is_empty() {
        return Ok(None);
    }
    if s.chars().count() > MEMO_MAX {
        return Err(format!("메모는 {MEMO_MAX}자까지"));
    }
    Ok(Some(s.to_string()))
}

/// 사이드바 폭 — 없거나 범위 밖이면 [`DEFAULT_SIDE_WIDTH`].
pub fn side_width(conn: &Connection) -> rusqlite::Result<i64> {
    Ok(settings::get(conn, SIDE_WIDTH_KEY)?
        .and_then(|v| v.parse().ok())
        .filter(|w| SIDE_WIDTHS.contains(w))
        .unwrap_or(DEFAULT_SIDE_WIDTH))
}

/// 접은 절 열쇠 목록 → 저장 값. 열쇠는 `^[a-z]+:([0-9]+|me)$` · [`MAX_FOLD_CHARS`] 자까지, [`MAX_FOLDED`] 개까지.
pub fn clean_folded(keys: &[String]) -> Result<String, String> {
    let ok = |k: &str| {
        k.len() <= MAX_FOLD_CHARS
            && k.split_once(':').is_some_and(|(screen, peer)| {
                !screen.is_empty()
                    && screen.bytes().all(|b| b.is_ascii_lowercase())
                    && (peer == "me"
                        || (!peer.is_empty() && peer.bytes().all(|b| b.is_ascii_digit())))
            })
    };
    if keys.len() > MAX_FOLDED || !keys.iter().all(|k| ok(k)) {
        return Err(format!(
            "ui_folded 는 '{{화면}}:{{상대 id | me}}' {MAX_FOLDED}개까지"
        ));
    }
    Ok(keys.join(","))
}

/// 접은 절 열쇠 목록(없으면 빈 목록).
pub fn folded(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    Ok(settings::get(conn, FOLDED_KEY)?
        .map(|v| {
            v.split(',')
                .filter(|k| !k.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default())
}

/// '나' 타일(표시 이름, 아이콘, 색) — 비었거나 틀린 값은 `None`(색 `None` = 흑연).
pub type MeTile = (Option<String>, Option<String>, Option<String>);

pub fn me_tile(conn: &Connection) -> rusqlite::Result<MeTile> {
    Ok((
        settings::get(conn, ME_ALIAS_KEY)?.and_then(|a| clean_alias(&a).ok().flatten()),
        settings::get(conn, ME_ICON_KEY)?.and_then(|i| clean_icon(&i).ok().flatten()),
        settings::get(conn, ME_COLOR_KEY)?.and_then(|c| clean_tile_color(&c).ok()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_effort_group_rules() {
        for ok in MODELS {
            assert!(valid_model(ok), "{ok}");
        }
        for bad in ["", "-x", "Sonnet", "claude-sonnet-5-5", "sonnet[1m]", "a;b"] {
            assert!(!valid_model(bad), "{bad}");
        }
        assert!(EFFORTS.iter().all(|e| valid_effort(e)));
        assert!(!valid_effort("HIGH") && !valid_effort(""));
        assert_eq!(clean_group("  개발팀 "), Ok(Some("개발팀".into())));
        assert_eq!(clean_group("   "), Ok(None));
        assert!(clean_group(&"가".repeat(33)).is_err());
        assert!(clean_group("개발\n팀").is_err() && clean_group("a\u{7}").is_err());
        assert_eq!(
            clean_group(&"가".repeat(32))
                .unwrap()
                .unwrap()
                .chars()
                .count(),
            32
        );
    }

    #[test]
    fn tile_icon_set_keys() {
        for k in TILE_ICONS {
            let v = format!("{TILE_ICON_PREFIX}{k}");
            assert_eq!(clean_icon(&v), Ok(Some(v.clone())));
        }
        for bad in ["set:", "set:dragon", "set:laptop", "set:gear", "set:robot", "set:../user_01", "set:user_01.png", "set:User_01", "set: user_01", "set:user_17", "user_01"] {
            assert!(clean_icon(bad).is_err(), "{bad}");
        }
        let mut sorted = TILE_ICONS;
        sorted.sort();
        assert_eq!(sorted, TILE_ICONS, "사전순");
    }

    #[test]
    fn alias_title_icon_rules() {
        assert_eq!(clean_alias(" 세일즈 "), Ok(Some("세일즈".into())));
        assert!(clean_alias(&"가".repeat(33)).is_err() && clean_alias("a\tb").is_err());
        assert_eq!(clean_title(""), Ok(None));
        assert!(clean_title(&"가".repeat(100)).is_ok() && clean_title(&"가".repeat(101)).is_err());
        let png = format!("{ICON_PREFIX}AAAANSUhEUgAAAFAAAABQCAYAAACOEfKt=");
        assert_eq!(clean_icon(&png), Ok(Some(png.clone())));
        assert_eq!(clean_icon(""), Ok(None), "빈 값 = 지움");
        for bad in [
            "data:image/svg+xml;base64,PHN2Zz4=".to_string(),
            "data:image/png;base64,AAAA".to_string(),
            format!("{ICON_PREFIX}\"><script>"),
            format!("{ICON_PREFIX}{}", "A".repeat(MAX_ICON_CHARS)),
        ] {
            assert!(clean_icon(&bad).is_err(), "{bad:.60}");
        }
    }

    #[test]
    fn theme_rules() {
        let conn = crate::db::open(std::path::Path::new(":memory:")).unwrap();
        assert_eq!(theme(&conn).unwrap(), "light", "미저장 기본값");
        for t in THEMES {
            settings::set(&conn, THEME_KEY, t).unwrap();
            assert_eq!(theme(&conn).unwrap(), t, "{t}");
        }
        for bad in ["", "blue", "LIGHT", "Dark", "paper "] {
            settings::set(&conn, THEME_KEY, bad).unwrap();
            assert_eq!(theme(&conn).unwrap(), "light", "목록 밖은 기본값: {bad}");
        }
    }
}
