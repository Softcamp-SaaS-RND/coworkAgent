# 피어 간 통신 아키텍처 — TLS 1.3 Raw Public Key 소켓 통신 · 프레임 프로토콜 · 재전송 보장

> 횡단 기술 노트. **coworkAgent 에 등록된 사용자(피어 PC) 간 통신 구조, TLS 1.3 상호 인증(mTLS), 프레임 프로토콜 및 오프라인 재전송(`outbox`) 메커니즘**을 다이어그램과 함께 정리한다.
> 정본 모듈 계약: [an_net](../manual/dev/an_net.md) · [an_agent](../manual/dev/an_agent.md) · [developer-guide](../manual/dev/developer-guide.md) §5 · §6 · §8.
> 관련 소스: `crates/net/src/{identity.rs, tls.rs, proto.rs, node.rs, invite.rs}` · `crates/agent/src/chat/{tx.rs, send.rs, inbound.rs}`.

---

## 1. 전체 통신 구간 개요 (로컬 HTTP vs 피어 TLS 1.3 소켓)

`coworkAgent`의 통신은 **PC 내부 로컬 구간**과 **PC 간 피어 구간**으로 엄격히 분리된다.
- **PC 내부(브라우저 웹UI · CLI ↔ 내 앱)**: 루프백(`127.0.0.1:{동적 포트}`) **HTTP + Bearer 토큰**(SSE `/api/events` 포함)을 사용한다.
- **사용자 간(내 앱 ↔ 상대 앱)**: 웹 서버나 중계 서버 없이 사내망(LAN)에서 **TCP 소켓(`0.0.0.0:47100`) 위에 TLS 1.3(RFC 7250 Raw Public Key 상호 인증)** 을 직접 맺어 통신한다.

```mermaid
flowchart LR
  subgraph PCA["PC A (질의 · 송신 측)"]
    UIA["브라우저 웹UI"] -- "HTTP 127.0.0.1:동적포트\nAuthorization: Bearer" --> APPA["coworkAgent 주 인스턴스\n(an-app / an-agent)"]
    CLIA["coworkAgent CLI"] -- "HTTP 127.0.0.1:동적포트\ninstance.json 토큰" --> APPA
    APPA --- DBA[("SQLite\n(peers / outbox / messages)")]
    APPA --- KEYA[["identity.key\n(Ed25519 PKCS#8)"]]
  end

  subgraph PCB["PC B (에이전트 등록 · 수신 측)"]
    APPB["coworkAgent 주 인스턴스\n(0.0.0.0:47100 수신)"] --- DBB[("SQLite\n(peers / outbox / messages)")]
    APPB --- KEYB[["identity.key\n(Ed25519 PKCS#8)"]]
    APPB -- "stdin (맥락 + 본문)\nspawn_blocking" --> RUNB["claude -p / codex exec\n(읽기 전용 가드)"]
  end

  APPA <== "TCP 47100 + TLS 1.3 소켓\nRFC 7250 Raw Public Key 양방향 인증\n[4B BE 길이 + JSON 프레임]" ==> APPB
  RUNB -- "HTTPS" --> LLM["AI 모델 서비스\n(사내망 외부)"]
```

---

## 2. 프로토콜 스택 및 계층 구조

사용자 간 통신은 HTTP/WebSocket을 거치지 않고 **TCP → TLS 1.3 (RPK mTLS) → 길이 프리픽스 바이너리 프레이밍 → JSON 직렬화 메시지**의 4계층으로 동작한다.

```mermaid
flowchart TB
  subgraph L4["4. 애플리케이션 메시지 계층 (proto::Request / Response)"]
    M1["페어링: Hello · Approve · Remove"]
    M2["접속/상태: Ping / Pong · Agents · Status · Progress"]
    M3["대화/요청: Message · Reply · Post · ReqState · Relay · Context"]
    M4["이력/공유: Edit · Delete · Clear · Leave · Share*"]
  end

  subgraph L3["3. 프레이밍 계층 (proto::write_frame / read_frame)"]
    F1["[ 4바이트 Big-Endian 길이 (u32) ] + [ UTF-8 JSON 바이트 (최대 64 KiB, 본문 16 KiB) ]\n연결 1개 = 요청 1건 + 응답 1건 송수신 후 즉시 소켓 종료"]
  end

  subgraph L2["2. 보안 · 인증 계층 (tls::server_config / client_config_pin)"]
    T1["tokio-rustls + ring 암호화 엔진\n• 프로토콜: TLS 1.3 전용 (TLS 1.2 이하 명시적 거부: tls12_refused)\n• 인증서 형태: X.509 CA 인증서 없이 RFC 7250 Raw Public Key (SPKI DER) 사용\n• 서명 스킴: SignatureScheme::ED25519 단일 고정\n• 상호 인증(mTLS): 클라이언트·서버 양쪽 모두 공개키 제시 및 핸드셰이크 서명 검증"]
  end

  subgraph L1["1. 전송 계층 (tokio::net::TcpListener / TcpStream)"]
    N1["• 기본 수신 포트: TCP 0.0.0.0:47100 (점유 시 OS 임의 포트 할당 후 Ping으로 전파)\n• 타임아웃: 수신(INBOUND_DEADLINE) 3초 · 발신(IO_DEADLINE) 10초\n• 동시 연결 제한: 전역 최대 32개(MAX_CONNS) · 출처 IP당 최대 4개(MAX_CONNS_PER_IP)"]
  end

  L4 --> L3 --> L2 --> L1
```

### 계층별 핵심 설계 포인트
1. **CA 인증서 없는 Raw Public Key (RFC 7250)**: 사내망 각 PC마다 사설 CA나 도메인 인증서를 발급·갱신할 수 없으므로, 설치 시 자동 생성되는 `identity.key`(**Ed25519**)의 공개키(`SubjectPublicKeyInfoDer`) 자체를 TLS 1.3 인증서 자리에 실어 양방향 서명을 검증한다.
2. **영구 소켓 연결이 아닌 요청당 연결 (1 Request = 1 TCP+TLS Connection)**: 상시 연결(Keep-Alive / WebSocket)을 유지하지 않고 요청 1건마다 소켓을 새로 맺어 응답 1건을 받은 뒤 즉시 닫는다(아래 §3 상세).

---

## 3. 연결 수명 주기 — 영구 소켓(Persistent)이 아닌 '요청당 단발성 연결'

`coworkAgent`의 피어 통신은 WebSocket이나 TCP Keep-Alive 같은 **영구 소켓 연결(Persistent Connection)을 일절 유지하지 않는다.**
모든 통신은 **`1 Request + 1 Response = 1 TCP + TLS 1.3 Connection`** 원칙으로 동작하며, 프레임 1왕복이 끝나면 즉시 `tls.shutdown()`으로 소켓을 닫는다.

### 3.1 요청 1건당 소켓 연결 · 해제 수명 주기 (`Node::exchange` ↔ `Node::handle`)

```mermaid
sequenceDiagram
  autonumber
  participant C as 발신 노드 (Node::exchange)
  participant S as 수신 노드 (Node::serve / handle)

  Note over C,S: 평상시(유휴 상태)에는 두 PC 사이에 열린 TCP 소켓이 0개다.

  rect rgb(235, 245, 255)
    Note over C,S: 단일 요청 처리 수명 (발신 전체 상한 IO_DEADLINE = 10초 / 수신 상한 INBOUND_DEADLINE = 3초)
    C->>S: 1. TcpStream::connect(addr) (TCP 3-way Handshake)
    S->>S: 2. IpSlot(IP당 ≤ 4) & Semaphore(전역 ≤ 32) 슬롯 획득
    C->>S: 3. TlsConnector::connect ↔ TlsAcceptor::accept (TLS 1.3 RPK 상호 인증 핸드셰이크)
    C->>S: 4. write_frame(Request) — [4B 길이 + JSON 요청 1건] 전송
    S->>S: 5. read_frame(Request) → answer() 처리 (DB 대기열 저장 등 비동기 위임 후 즉시 반환)
    S-->>C: 6. write_frame(Response) — [4B 길이 + JSON 응답 1건] 반환
    S->>C: 7. s.shutdown().await (TLS close_notify 송신 및 TCP 소켓 즉시 종료)
    S->>S: 8. _held(Semaphore, IpSlot) Drop — 수신 슬롯 즉시 반납
  end

  Note over C,S: 연결 종료 후 두 PC 사이 소켓은 다시 0개 (에이전트 실행 중에도 소켓을 열어 두지 않음)
```

### 3.2 왜 영구 소켓 대신 '요청당 연결'로 설계했는가?

```mermaid
flowchart LR
  subgraph PERSIST["❌ 영구 소켓 연결 방식 (WebSocket / Keep-Alive) 의 한계"]
    P1["N명의 동료와 페어링 시\n상시 N개의 TCP 세션 유지 필요"]
    P2["AI 에이전트 실행(최대 30분) 동안\n열린 소켓 대기 → 타임아웃·끊김 취약"]
    P3["절전 모드 · Wi-Fi/VPN 전환 · IP 변경 시\nHalf-Open(좀비 소켓) 감지 및 재연결 복잡"]
    P4["소수 피어가 수신 연결 슬롯(32개)을\n영구 독점하여 타 피어 통신 차단"]
  end

  subgraph PER_REQ["✅ coworkAgent의 요청당 단발성 연결 (Per-Request TLS)"]
    R1["유휴 시 열린 소켓 0개\n주기적 Heartbeat 트래픽 없음"]
    R2["요청(Message)과 응답(Reply)을 별도 연결로 분리\n→ 수신 즉시 Ok 반환 후 소켓 종료 (3초 내)"]
    R3["네트워크 변경·재부팅 시 다음 요청부터\n새 소켓으로 즉시 통신 (Outbox가 재시도)"]
    R4["수신 슬롯(전역 32 / IP당 4)을 수 ms만 쓰고\n즉시 반납하여 다수 피어와 원활히 통신"]
  end

  PERSIST -. "설계 전환" .-> PER_REQ
```

| 비교 항목 | 영구 소켓 연결 (Persistent Socket) | coworkAgent의 요청당 연결 (Per-Request Socket) |
|---|---|---|
| **소켓 수명** | 앱 실행 동안 계속 열려 있음 | **요청 1건 송신 → 응답 1건 수신 직후 즉시 `shutdown()`** (` INBOUND_DEADLINE` 3초 이내) |
| **에이전트 실행 대기** | 열린 소켓 위에서 답이 나올 때까지 대기 | **소켓을 열어 둔 채 기다리지 않음.** 요청(`Message`)은 DB 대기열에 넣고 즉시 `Ok` 후 연결 종료 → 수분 뒤 답이 완성되면 **반대 방향으로 새 TLS 연결**을 맺어 `Reply` 전송 |
| **유휴 시 네트워크 비용** | 연결 유지를 위한 주기적 Ping/Keep-Alive 필수 | **주기적 Ping 없음(유휴 트래픽 0).** 실제 프레임을 주고받을 때만 접속 시각(`seen_at`) 갱신 |
| **슬롯 고갈 방어** | 연결된 피어 수가 `MAX_CONNS`(32)를 넘으면 새 피어 접속 불가 | 슬롯을 수 밀리초(핸드셰이크 + DB 기록)만 점유하고 반납하므로 수십 명의 피어와도 32개 슬롯으로 충분 |
| **오프라인 · 끊김 복구** | 소켓 끊김 감지 루프 + 세션 재수립 상태 머신 필요 | 소켓은 원래 매번 끊어지므로 별도 재연결 상태가 없음. 전송 실패 시 로컬 SQLite `outbox` 줄이 백오프(5초~5분)하며 새 연결 시도 |

---

## 4. 페어링(초대) 및 공개키 고정(Key Pinning) 흐름

초대 메시지는 `coworkagent-invite:v1/{IP:포트}/{1회용 코드}/{지문 hex32}` 형태다.
수락 측(PC A)은 초대 토큰에 적힌 **지문(`SHA-256(SPKI)` 앞 16바이트)** 을 TLS 핸드셰이크 검증기(`Pin::Fingerprint`)에 걸어 **첫 연결부터 중간자 공격(MITM)을 차단**하고, 이후부터는 DB(`peers.spki`)에 저장된 바이트(`Pin::Key`)로 상대 서버 키를 고정한다.

```mermaid
sequenceDiagram
  autonumber
  actor UB as 사용자 B (초대 생성)
  participant B as PC B (수신 0.0.0.0:47100)
  participant A as PC A (수락 · 발신)
  actor UA as 사용자 A (초대 수락)

  UB->>B: 초대 생성 요청 (5분 유효 창 열림: PAIRING_WINDOW)
  B-->>UB: 초대 토큰 발급 (주소 + 1회용 코드 + B 공개키 지문 32자)
  UB->>UA: 메신저 등으로 초대 텍스트 전달
  UA->>A: 웹UI "초대 수락"에 붙여 넣기

  rect rgb(235, 245, 255)
    Note over A,B: [연결 1] Hello — 지문 고정(Pin::Fingerprint) TLS 1.3 핸드셰이크
    A->>B: TCP 연결 + TLS 1.3 ClientHello (A의 Ed25519 RPK 제시)
    B-->>A: ServerHello + B의 Ed25519 RPK 제시 + CertificateRequest
    A->>A: ServerKey 검증: SHA-256(B SPKI)[..16] == 초대 토큰의 지문 확인\n(불일치 시 핸드셰이크 즉시 중단 — 코드 유출 방지)
    B->>B: AnyClientKey 검증: A가 제시한 RPK의 TLS 1.3 Ed25519 서명 검증
    A->>B: Frame: Request::Hello { name, host, port, round, code }
    B->>B: 초대 코드 상수시간 비교(ct_eq) 통과 →\npeers 표에 A의 SPKI 저장 + B측 승인(my_ok=1) 자동 완료 + 창 닫음
    B-->>A: Frame: Response::Hello { name, host, approved: true } (소켓 종료)
  end

  A->>A: peers 표에 B의 SPKI 영구 고정 저장 (their_ok=1)

  rect rgb(235, 255, 240)
    Note over A,B: [연결 2] Approve — 공개키 바이트 고정(Pin::Key) TLS 1.3 핸드셰이크
    A->>B: TCP 연결 + TLS 1.3 (Pin::Key = 저장된 B의 SPKI와 정확히 일치해야 통과)
    A->>B: Frame: Request::Approve { round }
    B->>B: peer_certificates()[0]으로 A 식별 + 세대(round) 일치 확인 → their_ok=1
    B-->>A: Frame: Response::Ok (양쪽 모두 my_ok=1 & their_ok=1 페어링 완료)
  end
```

---

## 5. TLS 1.3 연결 수립 및 피어 인가 게이트 (수신 측 내부 흐름)

수신 측(`node::Node::serve`)은 TLS 핸드셰이크 단계에서 **"상대가 해당 공개키의 개인키를 실제로 보유했는가(키 보유 증명)"** 를 검증하고, 프레임 수신 후 `peer_certificates()[0]`에서 꺼낸 상대의 SPKI 바이트를 SQLite `peers` 테이블과 대조해 **인가(페어링 여부 확인)** 를 수행한다.

```mermaid
flowchart TD
  IN["TCP 연결 유입 (0.0.0.0:47100)"] --> G1{"동시 연결 제한 통과?\n전역 ≤ 32 & IP당 ≤ 4"}
  G1 -- "초과" --> DROP1["즉시 소켓 닫음"]
  G1 -- "통과 (INBOUND_DEADLINE 3초 시작)" --> TLS["TLS 1.3 핸드셰이크 (TlsAcceptor)\n• TLS 1.2 거부\n• 클라이언트 RPK 필수 (AnyClientKey)\n• Ed25519 서명 검증"]

  TLS -- "실패 / 타임아웃" --> DROP2["핸드셰이크 실패 · 소켓 종료"]
  TLS -- "성공" --> SPKI["tls.get_ref().1.peer_certificates()[0]\n상대 Ed25519 SPKI 추출"]

  SPKI --> READ["read_frame (4B BE 길이 ≤ 64 KiB + JSON 역직렬화)"]
  READ --> REQ{"Request 종류 분기"}

  REQ -- "Hello / Approve / Remove" --> PAIR["페어링 상태 머신 처리\n(초대 코드 확인 · IP당 오답 10회 차단 · 세대 검증)"]
  REQ -- "Ping / Agents / 대화·공유 프레임" --> AUTH{"peers 테이블 조회:\n해당 SPKI가 my_ok=1 & their_ok=1?"}

  AUTH -- "미페어링" --> ERR1["Response::Error { code: 'not_paired' }"]
  AUTH -- "페어링됨" --> UUID{"대화 요청인 경우\nRequest::ids_ok() (UUID 형식)?"}

  UUID -- "형식 위반" --> ERR2["Response::Error { code: 'invalid' }"]
  UUID -- "통과" --> TOUCH["peers::touch (seen_at 접속 시각 갱신)\n& Chat 처리기(inbound) 전달"]

  PAIR --> WRITE["write_frame(Response) 후 소켓 종료"]
  ERR1 --> WRITE
  ERR2 --> WRITE
  TOUCH --> WRITE
```

---

## 6. 메시지 왕복 · 비동기 대기열 · Outbox 재전송 구조

질의를 보낼 때 원격 에이전트(`claude -p` / `codex exec`)가 답을 만들기까지 수십 초~수 분이 걸릴 수 있다.
따라서 **질의 전달(`Message`)** 과 **에이전트 응답 전달(`Reply`)** 은 하나의 소켓 연결을 붙잡고 기다리지 않고, **서로 다른 별도의 단발성 TLS 연결**로 분리되어 동작한다. 모든 대화 프레임은 양쪽 모두 로컬 SQLite `outbox` 테이블에 먼저 기록되어 상대가 꺼져 있어도 안전하게 재전송된다.

```mermaid
sequenceDiagram
  autonumber
  actor UA as A 사용자
  participant A as PC A (질의 측)
  participant A_OB as PC A Outbox 줄(lane)
  participant B as PC B (응답 측)
  participant B_Q as PC B 실행 문 & 대기열
  participant B_OB as PC B Outbox 줄(lane)
  participant CL as claude -p / codex (PC B)

  UA->>A: 질문 입력 및 전송
  A->>A: DB 단일 트랜잭션:\n1) messages 저장 (state='sent')\n2) outbox 행 추가 (state='inflight')

  rect rgb(240, 248, 255)
    Note over A,B: [TLS 연결 1] A → B : Message 전송 (최대 10초 상한)
    A->>B: TLS 1.3 (Pin::Key) + Request::Message { conv, msg, agent, text, lc }
    alt B가 꺼져 있거나 네트워크 실패
      A->>A_OB: outbox 행을 'pending'으로 전환\n(5초 → 10초 → … 최대 5분 간격, 최대 24시간 재시도)
    else B 수신 성공
      B->>B: 페어링 · 집중(focus) · 에이전트 확인\nmessages 저장 (state='queued', 같은 msg UUID는 1회만)
      B-->>A: Response::Ok (즉시 응답 후 소켓 닫음 — 실행을 기다리지 않음)
      A->>A: outbox 행 삭제
    end
  end

  B->>B_Q: 대화별 순차 작업 깨움 (Chat::wake) & 실행 문(gate, 기본 동시 2건) 진입

  rect rgb(255, 250, 235)
    Note over B_OB,A: [TLS 연결 2..N] B → A : Progress (대기열 순서 · 실시간 단계 요약)
    B_Q->>B_OB: enqueue(Progress { state: 'queued'|'running', detail: {turns, tools, secs} })
    B_OB->>A: TLS 1.3 (Pin::Key) + Request::Progress (10초에 1회 이하, 키 합침)
    A-->>B_OB: Response::Ok (A 화면에 "처리 중 · 2턴 · Read 3 · 41초" 표시)
  end

  B_Q->>CL: stdin으로 맥락+본문 전달 (--session-id 또는 --resume)
  CL-->>B_Q: stream-json 결과 (응답 텍스트 · session_id · turns · duration_ms · 토큰 사용량)

  B_Q->>B: DB 단일 트랜잭션:\n1) 세션 ID · 요청 상태('done') · 답 메시지 저장\n2) outbox에 Reply 행 추가

  rect rgb(235, 255, 240)
    Note over B_OB,A: [TLS 연결 N+1] B → A : Reply 전달
    B_OB->>A: TLS 1.3 (Pin::Key) + Request::Reply { conv, msg, reply_to, text, ok, turns, ctx }
    A->>A: 답 메시지 저장 + 원 질문 'done' 갱신 + 알림 발생
    A-->>B_OB: Response::Ok (소켓 닫음)
    B_OB->>B_OB: outbox 행 삭제
  end
```

---

## 7. 주소 자동 추적 (`Ping` / `announce`) 및 포트 폴백

사내망에서 DHCP로 인해 동료 PC의 IP가 바뀌거나, 기본 포트(`47100`)가 다른 프로세스에 점유되어 임의 포트로 뜬 경우에도 **고정된 Ed25519 공개키 인증** 덕분에 재페어링 없이 주소를 자동으로 갱신한다.

```mermaid
stateDiagram-v2
  [*] --> BindDefault: 앱 시작 (bind_peer_port)
  BindDefault --> Listening47100: 0.0.0.0:47100 바인드 성공
  BindDefault --> ListeningRandom: 47100 사용 중 → 0.0.0.0:0 (OS 임의 포트 할당)\n+ 점유 프로세스(PID/이름) 감지

  Listening47100 --> Announce: node.announce()
  ListeningRandom --> Announce: node.announce()

  state Announce {
    [*] --> SendPing: 페어링된 모든 상대에게\nTLS 1.3 Request::Ping { port: 내_수신_포트 } 발신
    SendPing --> PeerUpdate: 상대 PC가 TLS 서명으로 내 Ed25519 공개키 확인 후\n(연결 출처 IP, Ping.port)로 peers.addr 자동 갱신
    PeerUpdate --> FlushOutbox: 상대 PC가 나에게 쌓여 있던 outbox 대기 행을 즉시 재전송(hurry)
  }
```

---

## 8. 핵심 보안 및 제한 상수 요약 (`crates/net`)

| 항목 | 상수 / 설정 | 값 | 역할 및 방어 목적 |
|---|---|---|---|
| **기본 수신 포트** | `node::PEER_PORT` | `TCP 47100` | 피어 간 직접 수신 포트 (점유 시 임의 포트 폴백) |
| **TLS 버전** | `rustls::version::TLS13` | `TLS 1.3 전용` | 다운그레이드 공격 방지 (`verify_tls12_signature` 무조건 거부) |
| **인증서 · 서명** | `SignatureScheme::ED25519` | `Ed25519 RPK` | RFC 7250 원시 공개키 양방향 인증 및 키 고정(`Pin::Key` / `Pin::Fingerprint`) |
| **최대 프레임 크기** | `proto::MAX_FRAME` | `64 KiB` | 버퍼 할당 전 4바이트 길이 헤더 검사로 메모리 고갈 차단 |
| **최대 본문 크기** | `proto::MAX_TEXT` | `16 KiB` | 단일 메시지 본문 크기 상한 |
| **수신 연결 타임아웃** | `node::INBOUND_DEADLINE` | `3초` | 미인증 느린 연결(Slowloris류)의 슬롯 점유 방지 |
| **발신 입출력 타임아웃** | `node::IO_DEADLINE` | `10초` | TCP 연결 + TLS 핸드셰이크 + 프레임 왕복 전체 상한 |
| **동시 수신 연결 수** | `node::MAX_CONNS` / `MAX_CONNS_PER_IP` | `전역 32 / IP당 4` | 연결 슬롯 고갈(DoS) 방지 |
| **초대 유효 시간 · 오답 제한** | `PAIRING_WINDOW` / `MAX_CODE_MISSES` | `5분 / IP당 10회` | 초대 코드 무차별 대입(Brute-force) 차단 |
| **오프라인 재전송 한도** | `outbox` 백오프 (`chat::tx`) | `5초~5분 간격 / 24시간` | 상대 PC 종료 · 일시 네트워크 단절 시 메시지 유실 방지 |
