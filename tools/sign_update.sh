#!/bin/sh
# macOS 자동 업데이트용 서명 — `sign_update.sh <릴리스에 올릴 실행 파일> <태그 vX.Y.Z>` → `<파일>.sig`(Ed25519 원본 64바이트).
# 메시지 = "coworkAgent-update-v1\n" + 태그 + "\n" + 파일 바이트 (`update::verify_signed` 와 같다 — 앱에 박은 공개키 `UPDATE_KEY` 의 짝 개인키로).
# 개인키: ${COWORKAGENT_UPDATE_KEY:-~/.config/coworkAgent/update-signing.pem}. openssl 3 필요(macOS 기본 LibreSSL 은 -rawin 없음 — `brew install openssl`).
set -eu
[ $# -eq 2 ] || { echo "사용법: $0 <파일> <vX.Y.Z>" >&2; exit 2; }
file=$1 tag=$2
case $tag in v[0-9]*.[0-9]*.[0-9]*) ;; *) echo "태그 꼴이 아니다: $tag" >&2; exit 2 ;; esac
key=${COWORKAGENT_UPDATE_KEY:-$HOME/.config/coworkAgent/update-signing.pem}
[ -f "$key" ] || { echo "개인키 없음: $key" >&2; exit 1; }
openssl=${OPENSSL:-$(command -v /opt/homebrew/bin/openssl || command -v /usr/local/opt/openssl/bin/openssl || command -v openssl)}
"$openssl" version | grep -q '^OpenSSL 3' || { echo "openssl 3 필요(OPENSSL=경로)" >&2; exit 1; }
msg=$(mktemp)
trap 'rm -f "$msg"' EXIT
{ printf 'coworkAgent-update-v1\n%s\n' "$tag"; cat "$file"; } > "$msg"
"$openssl" pkeyutl -sign -inkey "$key" -rawin -in "$msg" -out "$file.sig"
echo "$file.sig $(wc -c < "$file.sig") bytes"
