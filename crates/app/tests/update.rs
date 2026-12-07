//! 자동 업데이트(#1y · #30) — 로컬 HTTP 서버를 릴리스 주소로.

use an_app::update::{self, Outcome};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const ASSET: &str = "coworkAgent.exe";
/// 서명 · 제품 확인 통과(확인 자체는 [`authenticode_rejects_unsigned`] · [`real_signed_release`]).
fn ok(_: &Path, _: &str) -> io::Result<()> {
    Ok(())
}
/// 이 PC 와 같은 아키텍처의 최소 실행 파일 머리 + 꼬리 `tail` — Windows 는 PE(`MZ` · `e_lfanew` = 0x40 · `PE\0\0` · Machine), macOS 는 64비트 Mach-O(`MH_MAGIC_64` · cputype).
fn pe(tail: &[u8]) -> Vec<u8> {
    if cfg!(target_os = "macos") {
        let cpu: u32 = if cfg!(target_arch = "aarch64") { 0x0100_000C } else { 0x0100_0007 };
        let mut b = 0xFEED_FACFu32.to_le_bytes().to_vec();
        b.extend_from_slice(&cpu.to_le_bytes());
        b.extend_from_slice(tail);
        return b;
    }
    let mut b = vec![0u8; 0x40];
    b[..2].copy_from_slice(b"MZ");
    b[0x3C] = 0x40;
    b.extend_from_slice(b"PE\0\0");
    let machine: u16 = if cfg!(target_arch = "aarch64") { 0xAA64 } else { 0x8664 };
    b.extend_from_slice(&machine.to_le_bytes());
    b.extend_from_slice(tail);
    b
}
/// [`pe`] 에서 아키텍처 값이 있는 자리 · 그 값을 자르는 길이.
const ARCH_AT: usize = if cfg!(target_os = "macos") { 4 } else { 0x44 };
const CUT_AT: usize = if cfg!(target_os = "macos") { 6 } else { 0x42 };

/// 경로 → (상태, 넘길 주소, 본문). 없는 경로는 404.
type Routes = Arc<Mutex<HashMap<String, (u16, Option<String>, Vec<u8>)>>>;

struct Server {
    base: String,
    routes: Routes,
}

impl Server {
    fn start() -> Server {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/releases", listener.local_addr().unwrap());
        let routes: Routes = Arc::default();
        let r = routes.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { continue };
                let mut line = String::new();
                let mut rd = BufReader::new(s.try_clone().unwrap());
                if rd.read_line(&mut line).is_err() {
                    continue;
                }
                loop {
                    let mut h = String::new();
                    if rd.read_line(&mut h).is_err() || h == "\r\n" || h.is_empty() {
                        break;
                    }
                }
                let path = line.split(' ').nth(1).unwrap_or("").to_string();
                let (code, loc, body) = r.lock().unwrap().get(&path).cloned().unwrap_or((404, None, b"no".to_vec()));
                let mut head = format!("HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n", body.len());
                if let Some(l) = loc {
                    head.push_str(&format!("Location: {l}\r\n"));
                }
                head.push_str("\r\n");
                let _ = s.write_all(head.as_bytes());
                let _ = s.write_all(&body);
            }
        });
        Server { base, routes }
    }

    fn set(&self, path: &str, code: u16, loc: Option<String>, body: &[u8]) {
        self.routes.lock().unwrap().insert(format!("/releases{path}"), (code, loc, body.to_vec()));
    }

    /// `latest` → 그 태그로 넘김.
    fn latest(&self, tag: &str) {
        self.set("/latest", 302, Some(format!("{}/tag/{tag}", self.base)), b"");
    }

    fn release(&self, tag: &str, bytes: &[u8]) {
        self.set(&format!("/download/{tag}/{ASSET}"), 200, None, bytes);
    }
}

fn exe(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("an-app-update-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(ASSET);
    std::fs::write(&exe, b"OLD").unwrap();
    exe
}

fn with_ext(exe: &std::path::Path, ext: &str) -> PathBuf {
    PathBuf::from(format!("{}{ext}", exe.display()))
}

/// 더 새 정식 릴리스 — 바꾸고(`.old` 에 옛 파일) `Updated`. 자산은 다른 주소로 넘겨도(GitHub 내려받기 주소) 따라간다.
#[test]
fn update_applies_newer() {
    let (srv, exe) = (Server::start(), exe("apply"));
    srv.latest("v9.0.0");
    srv.set(&format!("/download/v9.0.0/{ASSET}"), 302, Some(format!("{}/cdn/blob", srv.base)), b"");
    srv.set("/cdn/blob", 200, None, &pe(b"new"));
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::Updated("v9.0.0".into()));
    assert_eq!(std::fs::read(&exe).unwrap(), pe(b"new"));
    assert_eq!(std::fs::read(with_ext(&exe, ".old")).unwrap(), b"OLD");
    assert!(!with_ext(&exe, ".new").exists());
}

/// 이 PC 의 실행 파일 꼴이 아니면(200 으로 온 오류 · 로그인 페이지 · `MZ` 만 · 잘린 머리 · 다른 아키텍처) — 바꾸지 않는다.
#[test]
fn update_rejects_non_exe() {
    let (srv, exe) = (Server::start(), exe("nonexe"));
    srv.latest("v9.0.0");
    let mut other = pe(b"x");
    other[ARCH_AT] ^= 0xFF; // 아키텍처 값을 다른 값으로
    for body in [b"<html>sign in</html>".to_vec(), b"MZ new".to_vec(), pe(b"")[..CUT_AT].to_vec(), other] {
        srv.release("v9.0.0", &body);
        assert!(matches!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::Rejected(ref t, _) if t == "v9.0.0"), "{body:?}");
    }
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
    assert!(!with_ext(&exe, ".old").exists() && !with_ext(&exe, ".new").exists());
}

/// 서명 확인이 실패하면 — 바꾸지 않고 받아 쓴 `.new` 도 지운다.
#[test]
fn update_rejects_untrusted() {
    let (srv, exe) = (Server::start(), exe("untrusted"));
    srv.latest("v9.0.0");
    srv.release("v9.0.0", &pe(b"new"));
    let deny = |p: &Path, tag: &str| -> io::Result<()> {
        assert_eq!((std::fs::read(p).unwrap(), tag), (pe(b"new"), "v9.0.0"), "받은 파일 · 그 태그를 확인한다");
        Err(io::Error::other("서명 없음"))
    };
    // 확인에 실패한 태그는 `Rejected` — 부른 쪽이 건너뛰기 파일에 적어 다음 시작마다 다시 받지 않는다.
    assert!(matches!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, deny), Outcome::Rejected(ref t, _) if t == "v9.0.0"));
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
    assert!(!with_ext(&exe, ".old").exists() && !with_ext(&exe, ".new").exists());
}

/// 서명 없는 exe(이 시험 실행 파일 — 버전 리소스도 없음) · 없는 파일 — Authenticode · 제품 확인 실패.
#[cfg(windows)]
#[test]
fn authenticode_rejects_unsigned() {
    let me = std::env::current_exe().unwrap();
    let gone = me.with_file_name("no-such.exe");
    assert!(update::authenticode(&me, update::SIGNER).is_err() && update::authenticode(&gone, update::SIGNER).is_err());
    assert!(update::identity(&me, update::PRODUCT, "v0.1.0").is_err() && update::identity(&gone, update::PRODUCT, "v0.1.0").is_err());
    assert!(update::verify(&me, "v0.1.0").is_err());
}

/// 전에 뜨지 못해 되돌린 태그는 다시 받지 않는다 — 다음 태그는 받는다.
#[test]
fn update_skips_rolled_back_tag() {
    let (srv, exe) = (Server::start(), exe("skip"));
    srv.latest("v9.0.0");
    srv.release("v9.0.0", &pe(b"new"));
    assert!(matches!(update::check(&srv.base, ASSET, "1.0.1", Some("v9.0.0"), &exe, ok), Outcome::Skipped(_)));
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", Some("v8.0.0"), &exe, ok), Outcome::Updated("v9.0.0".into()));
}

/// 새 버전이 뜨지 못하면 되돌린다 — `.old` 가 제자리로 · 새 것은 `.bad`, 준비되면(`settled`) `.old` 를 지워 되돌릴 것이 없다.
#[test]
fn update_rollback_and_settled() {
    let (srv, exe) = (Server::start(), exe("rollback"));
    srv.latest("v9.0.0");
    srv.release("v9.0.0", &pe(b"new"));
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::Updated("v9.0.0".into()));
    assert!(update::pending(&exe), "교체 뒤 아직 뜨지 않음");
    assert!(update::rollback(&exe).unwrap());
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
    assert_eq!(std::fs::read(with_ext(&exe, ".bad")).unwrap(), pe(b"new"));
    assert!(!update::pending(&exe) && !update::rollback(&exe).unwrap(), "되돌릴 것 없음");
    update::clean(&exe);
    assert!(!with_ext(&exe, ".bad").exists());
    // 다시 바꾸고 이번엔 제대로 뜸 — `.old` 를 지운다.
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::Updated("v9.0.0".into()));
    update::settled(&exe);
    assert!(!update::pending(&exe) && !update::rollback(&exe).unwrap());
    assert_eq!(std::fs::read(&exe).unwrap(), pe(b"new"));
}

/// 같은 · 낮은 버전 — 받지도 않는다. 버전 비교는 숫자로(1.0.10 > 1.0.9), 꼴이 틀리면 새 버전이 아니다.
#[test]
fn update_skips_same_or_lower() {
    let (srv, exe) = (Server::start(), exe("same"));
    for tag in ["v1.0.1", "v0.9.0"] {
        srv.latest(tag);
        srv.release(tag, &pe(b"new"));
        assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::UpToDate, "{tag}");
    }
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
    assert!(update::newer("v1.0.10", "1.0.9"));
    assert!(update::newer("v2.0.0", "1.9.9"));
    for (tag, cur) in [("v1.0.9", "1.0.10"), ("v1.0", "1.0.0"), ("v1.0.0-rc1", "0.1.0"), ("latest", "1.0.0"), ("v1.0.0.1", "0.1.0")] {
        assert!(!update::newer(tag, cur), "{tag} vs {cur}");
    }
}

/// 정식 릴리스가 없으면(사전 배포만 — `latest` 가 `/releases` 로 넘김) 또는 넘기지 않으면 — 최신으로 본다.
#[test]
fn update_skips_no_latest() {
    let (srv, exe) = (Server::start(), exe("nolatest"));
    srv.set("/latest", 302, Some(srv.base.clone()), b"");
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::UpToDate);
    srv.set("/latest", 200, None, b"<html>");
    assert_eq!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::UpToDate);
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
}

/// 받기 실패(500 · 서버 없음) — 바꾸지 않고 `Skipped`.
#[test]
fn update_download_fail_keeps_exe() {
    let (srv, exe) = (Server::start(), exe("dlfail"));
    srv.latest("v9.0.0");
    srv.set(&format!("/download/v9.0.0/{ASSET}"), 500, None, b"err");
    assert!(matches!(update::check(&srv.base, ASSET, "1.0.1", None, &exe, ok), Outcome::Skipped(_)));
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let gone = format!("http://{closed}/releases");
    assert!(matches!(update::check(&gone, ASSET, "1.0.1", None, &exe, ok), Outcome::Skipped(_)));
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
}

/// 다음 시작에 지난 교체 · 되돌리기가 남긴 `.new` · `.bad` 를 지운다 — `.old`(되돌릴 것)는 남긴다.
#[test]
fn update_clean_leftovers() {
    let exe = exe("clean");
    for (ext, b) in [(".old", b"x"), (".new", b"y"), (".bad", b"z")] {
        std::fs::write(with_ext(&exe, ext), b).unwrap();
    }
    update::clean(&exe);
    assert!(!with_ext(&exe, ".new").exists() && !with_ext(&exe, ".bad").exists());
    assert!(update::pending(&exe), ".old 는 새 버전이 뜰 때까지");
    assert_eq!(std::fs::read(&exe).unwrap(), b"OLD");
}

/// 실제 배포처(github.com — 네트워크 필요, 손으로 `--ignored`) — OS 인증서 저장소로 TLS 가 되고 `latest` 를 읽는다.
#[test]
#[ignore]
fn real_github_latest() {
    let tag = update::latest_tag(update::RELEASES).expect("github.com 에 닿는다");
    println!("latest = {tag:?}");
}

/// 실제 배포처의 최신 정식 릴리스 exe(네트워크 필요, 손으로 `--ignored`) — 서명 · 제품 · 태그 버전이 통과하고, 다른 서명자 이름 · 다른 제품 이름 ·
/// 더 높은 태그(서명된 옛 버전을 높은 태그에 붙이기) · 고친 사본은 실패.
#[cfg(windows)]
#[test]
#[ignore]
fn real_signed_release() {
    let tag = update::latest_tag(update::RELEASES).unwrap().expect("정식 릴리스가 있다");
    let exe = exe("real");
    let got = update::check(update::RELEASES, ASSET, "0.0.1", None, &exe, |p, tag| {
        update::authenticode(p, "someone else").expect_err("다른 서명자 이름은 실패");
        update::identity(p, "otherProduct", tag).expect_err("다른 제품 이름은 실패");
        update::verify(p, "v99.0.0").expect_err("태그와 파일 버전이 다르면 실패");
        update::verify(p, tag)
    });
    assert_eq!(got, Outcome::Updated(tag));
    // 한 바이트 고친 사본 — 서명이 깨진다.
    let mut bytes = std::fs::read(&exe).unwrap();
    bytes[0x400] ^= 0xFF;
    let bad = with_ext(&exe, ".tampered.exe");
    std::fs::write(&bad, &bytes).unwrap();
    assert!(update::authenticode(&bad, update::SIGNER).is_err());
}

/// 시험 서명키(고정 시드) — 짝 공개키로 [`update::verify_signed`] 를 부른다. 서명 메시지 = 머리 + 태그 + `\n` + 파일(릴리스 서명 도구 `tools/sign_update.sh` 와 같다).
fn sign(file: &[u8], tag: &str, seed: u8) -> (Vec<u8>, [u8; 32]) {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let pair = Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap();
    let mut msg = b"coworkAgent-update-v1\n".to_vec();
    msg.extend_from_slice(tag.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(file);
    (pair.sign(&msg).as_ref().to_vec(), pair.public_key().as_ref().try_into().unwrap())
}

/// 같은 파일 · 같은 태그 · 맞는 키면 통과, 파일 한 바이트 · 다른 태그(옛 서명을 높은 태그에 붙이기) · 다른 키 · 잘린 서명 · 빈 서명은 실패.
#[test]
fn signature_binds_file_tag_and_key() {
    let file = pe(b"release body");
    let (sig, key) = sign(&file, "v9.0.0", 7);
    assert!(update::verify_signed(&file, "v9.0.0", &sig, &key).is_ok());
    let mut bent = file.clone();
    *bent.last_mut().unwrap() ^= 1;
    assert!(update::verify_signed(&bent, "v9.0.0", &sig, &key).is_err(), "고친 파일");
    assert!(update::verify_signed(&file, "v9.0.1", &sig, &key).is_err(), "다른 태그");
    assert!(update::verify_signed(&file, "v9.0.0", &sig, &sign(&file, "v9.0.0", 8).1).is_err(), "다른 키");
    assert!(update::verify_signed(&file, "v9.0.0", &sig[..63], &key).is_err(), "잘린 서명");
    assert!(update::verify_signed(&file, "v9.0.0", b"", &key).is_err(), "빈 서명");
}

/// 앱에 박은 공개키가 32바이트 Ed25519 점으로 읽히고, 다른 시험 키의 서명은 받지 않는다.
#[test]
fn embedded_key_rejects_foreign_signature() {
    let file = pe(b"x");
    let (sig, _) = sign(&file, "v9.0.0", 7);
    assert!(update::verify_signed(&file, "v9.0.0", &sig, &update::UPDATE_KEY).is_err());
}

/// Mach-O 꼴 — universal 은 이 PC 아키텍처 조각이 있을 때, 단일은 cputype 이 같을 때만.
#[test]
fn macho_shape() {
    let (arm, x64): (u32, u32) = (0x0100_000C, 0x0100_0007);
    let fat = |cpus: &[u32]| {
        let mut b = 0xCAFE_BABEu32.to_be_bytes().to_vec();
        b.extend_from_slice(&(cpus.len() as u32).to_be_bytes());
        for c in cpus {
            b.extend_from_slice(&c.to_be_bytes());
            b.extend_from_slice(&[0u8; 16]);
        }
        b
    };
    assert!(update::is_native_macho(&fat(&[x64, arm])), "universal 둘");
    let (mine, other) = if cfg!(target_arch = "aarch64") { (arm, x64) } else { (x64, arm) };
    assert!(update::is_native_macho(&fat(&[mine])));
    assert!(!update::is_native_macho(&fat(&[other])), "다른 아키텍처만");
    assert!(!update::is_native_macho(&fat(&[])) && !update::is_native_macho(&0xCAFE_BABEu32.to_be_bytes()), "조각 없음 · 잘림");
    let thin = |c: u32| [0xFEED_FACFu32.to_le_bytes(), c.to_le_bytes()].concat();
    assert!(update::is_native_macho(&thin(mine)) && !update::is_native_macho(&thin(other)));
    assert!(!update::is_native_macho(b"<html>") && !update::is_native_macho(b""));
}

/// `tools/sign_update.sh` 가 만든 서명이 앱에 박은 공개키로 통과하는가(손으로 — 릴리스 PC): `SIGNED_FILE` · `SIGNED_TAG` · `SIGNED_SIG`(= `<파일>.sig`) 환경 변수.
#[test]
#[ignore = "릴리스 서명 도구 산출물이 있어야"]
fn tool_signature_matches_embedded_key() {
    let var = |k| std::env::var(k).unwrap_or_else(|_| panic!("{k} 필요"));
    let (file, sig, tag) = (std::fs::read(var("SIGNED_FILE")).unwrap(), std::fs::read(var("SIGNED_SIG")).unwrap(), var("SIGNED_TAG"));
    update::verify_signed(&file, &tag, &sig, &update::UPDATE_KEY).unwrap();
    assert!(update::verify_signed(&file, "v0.0.0", &sig, &update::UPDATE_KEY).is_err());
}

/// 시험 고정값 — [`pe`] 가 이 PC 의 실행 파일 꼴이어야 `update_*` 가 바꾸기까지 간다(고정값의 NUL 바이트가 공백으로 바뀌면 모두 `Rejected`).
#[test]
fn fixture_is_native_exe() {
    assert!(update::is_native_exe(&pe(b"x")), "시험 고정값이 이 PC 의 실행 파일 꼴이 아니다");
    assert!(!update::is_native_exe(b"MZ not a pe"), "아닌 것은 아니다");
}
