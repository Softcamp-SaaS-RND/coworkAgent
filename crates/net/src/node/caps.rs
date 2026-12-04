//! 상대 능력 확인 — `Ping` · `Pong` 으로 집중 · 아는 요청 종류를 묻는다.
use super::{Node, parse_addr, refused};
use crate::proto::{Request, Response};
use an_core::db::db_err;
use an_core::peers::{self, Peer};
use std::io;
use std::sync::Arc;

/// `Pong` 이 알린 상대 상태 — 이전 버전이 싣지 않은 깃발은 거짓.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Caps {
    /// 상대가 집중 중.
    pub focus: bool,
    /// `Request::Context` 를 앎.
    pub ctx: bool,
    /// `Request::Share*` 를 앎.
    pub share: bool,
    /// `Request::Leave` 를 앎.
    pub leave: bool,
    /// `Request::Clear` 를 앎.
    pub clear: bool,
    /// `Request::Files` · `Request::FileRead` 를 앎.
    pub files: bool,
}

impl Node {
    /// 연결 확인 — 상대가 집중 중인가를 돌려주고, 받은 `Pong` 을 접속 상태로 남긴다(거절 · 전송 오류는 남기지 않는다).
    pub async fn ping(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.focus)
    }

    /// 상대가 `Request::Context` 를 아는가 — [`ping`](Self::ping) 처럼 접속 상태를 남긴다. 닿지 않으면 오류(보내는 줄은 다시 보낸다).
    pub async fn knows_context(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.ctx)
    }

    /// 상대가 `Request::Share*` 를 아는가 — [`knows_context`](Self::knows_context) 와 같다.
    pub async fn knows_share(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.share)
    }

    /// 상대가 `Request::Leave` 를 아는가 — [`knows_context`](Self::knows_context) 와 같다.
    pub async fn knows_leave(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.leave)
    }

    /// 상대가 `Request::Clear` 를 아는가 — [`knows_context`](Self::knows_context) 와 같다.
    pub async fn knows_clear(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.clear)
    }

    /// 상대가 `Request::Files` · `Request::FileRead` 를 아는가 — [`knows_context`](Self::knows_context) 와 같다.
    pub async fn knows_files(&self, id: i64) -> io::Result<bool> {
        self.caps(id).await.map(|c| c.files)
    }

    /// 상대가 아는 요청 종류 · 집중 — `Ping` 의 답. 접속 상태를 남긴다.
    pub async fn caps(&self, id: i64) -> io::Result<Caps> {
        let peer = self.peer(id)?;
        match self
            .send(
                parse_addr(&peer.addr)?,
                Some(peer.spki),
                &Request::Ping { port: self.me.port },
            )
            .await?
        {
            (
                Response::Pong {
                    focus,
                    ctx,
                    share,
                    leave,
                    clear,
                    files,
                },
                _,
            ) => {
                peers::set_presence(&self.db(), id, focus).map_err(db_err)?;
                Ok(Caps { focus, ctx, share, leave, clear, files })
            }
            (other, _) => Err(refused(other)),
        }
    }

    /// 시작 알림 — 페어링된 상대 모두에 [`ping`](Self::ping) 한 번(상대별 작업, 실패는 넘어간다). 내 수신 포트를 실어 상대가 바뀐 주소를
    /// 따라오게 하고 집중을 받는다. 주기 확인은 없다 — 접속 시각은 통신할 때만 갱신.
    pub async fn announce(self: Arc<Self>) {
        let Ok(peers) = self.peers() else {
            return;
        };
        for p in peers.into_iter().filter(Peer::paired) {
            let me = self.clone();
            tokio::spawn(async move {
                let _ = me.ping(p.id).await;
            });
        }
    }
}
