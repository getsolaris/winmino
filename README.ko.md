<p align="center">
  <img src="./assets/readme-banner.jpg" alt="Winmino — 데스크톱 창 위 도미노" width="100%" />
</p>

<h1 align="center">Winmino</h1>

<p align="center">
  <a href="./README.md">English</a> · <strong>한국어</strong>
</p>

<p align="center">
  <strong>Desktop Window Dominoes</strong> — 열려 있는 데스크톱 창 위에 2D 물리 도미노와 루브 골드버그 장치를 직접 배치하고, 화면을 가로지르는 연쇄 반응을 즐겨보세요.<br />
  <sub><em>AI 코딩 에이전트나 빌드가 끝나길 기다리다 지루할 때, <code>Thinking...</code>만 멍하니 보지 말고 한 번 써보세요!</em></sub>
</p>

<p align="center">
  <a href="https://github.com/getsolaris/winmino/releases/latest"><img src="https://img.shields.io/github/v/release/getsolaris/winmino?style=flat-square&color=0EA5E9" alt="최신 릴리즈" /></a>
  <a href="https://github.com/getsolaris/winmino/releases"><img src="https://img.shields.io/github/downloads/getsolaris/winmino/total?style=flat-square&color=6366F1" alt="다운로드 수" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-111827?style=flat-square&logo=apple&logoColor=white" alt="macOS 및 Windows" />
  <img src="https://img.shields.io/badge/Tauri-2.x-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust-Rapier2D-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Rust + Rapier2D" />
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-22C55E?style=flat-square" alt="MIT 라이선스" /></a>
</p>

<p align="center">
  <a href="#다운로드"><strong>다운로드</strong></a> ·
  <a href="#데모">데모</a> ·
  <a href="#주요-기능">주요 기능</a> ·
  <a href="#조작법-및-단축키">조작법</a> ·
  <a href="#동작-원리">동작 원리</a> ·
  <a href="#소스에서-직접-빌드">소스 빌드</a>
</p>

---

## 데모

<p align="center">
  <img src="./assets/demo.gif" alt="Winmino 멀티 윈도우 도미노 및 루브 골드버그 연쇄 반응 데모" width="100%" />
</p>

<p align="center">
  <sub>4개 데스크톱 창을 넘나드는 Rapier2D 물리 연쇄 반응 + <code>⌘⇧R</code> 즉시 리플레이 + <code>Inertia</code> 창 드래그 — <a href="./assets/demo.mp4">사운드 포함 HD 1080p MP4 (60fps)</a></sub>
</p>

---

## 다운로드

[**GitHub Releases**](https://github.com/getsolaris/winmino/releases/latest)에서 최신 설치 파일을 바로 받을 수 있습니다 — 약 3~7 MB의 가벼운 네이티브 바이너리며 앱 내 자동 업데이트를 지원합니다.

| 플랫폼 | 설치 파일 | 비고 |
| --- | --- | --- |
| **macOS (Apple Silicon / M1–M4)** | [`Winmino_*_aarch64.dmg`](https://github.com/getsolaris/winmino/releases/latest) | ~7.1 MB · Apple 서명 및 공증 완료 |
| **macOS (Intel)** | [`Winmino_*_x64.dmg`](https://github.com/getsolaris/winmino/releases/latest) | ~7.5 MB · Apple 서명 및 공증 완료 |
| **Windows (x64)** | [`Winmino_*_x64-setup.exe`](https://github.com/getsolaris/winmino/releases/latest) / `.msi` | ~3.3–4.8 MB |

---

## 주요 기능

- **실시간 멀티 모니터 창 경계 감지 (Z-order 클리핑)** — 연결된 모든 모니터의 열려 있는 창을 실시간으로 추적하며(Z-order 클리핑, 디스플레이 핫플러그 자동 리사이즈, Windows HiDPI 및 `DWMWA_CLOAKED` 필터링 포함), 실제로 보이는 창 상단 경계와 화면 바닥에만 깔끔하게 스냅됩니다.
- **3가지 도미노 타입**
  - **Classic** — 균형 잡힌 기본 아이보리 도미노.
  - **Heavy Steel** — 밀도와 운동량이 높은 묵직한 강철 도미노.
  - **Light** — 가볍고 경쾌하게 연쇄 전도되는 라이트 도미노.
- **7가지 물리 장치 (루브 골드버그)**
  - **Marble (구슬)** — 창 상단을 굴러가다 모서리에서 포물선을 그리며 낙하합니다.
  - **Ramp (경사로)** — 창과 창 사이의 간격을 잇거나 구슬을 가속합니다.
  - **Trampoline (트램펄린)** — 떨어진 구슬이나 도미노를 인접한 높은 창으로 튕겨 올립니다.
  - **Seesaw (시소)** — 회전축(Revolute joint) 지렛대로 반대편 물체를 쏘아 올립니다.
  - **Spinner (풍차)** — 360° 자유 회전하는 4날 풍차로 떨어지는 물체를 튕겨내거나 방향을 바꿉니다.
  - **Portal (포털)** — 쌍으로 연결된 입구/출구 포털로 구슬과 도미노를 다른 창으로 순간이동시켜 무한 루프를 만듭니다.
  - **Goal Bell (피니시 벨)** — 닿으면 맑은 하모닉 종소리·컨페티와 함께 결과 요약(쓰러진 개수·소요 시간)을 표시합니다.
- **자동 배치, 트리거 웹훅 & 코스 공유**
  - **자동 배치 (Auto-Fill)** — 버튼 한 번으로 열려 있는 창 상단을 따라 도미노·구슬·연결 경사로·피니시 벨 코스를 자동 생성합니다.
  - **로컬 트리거 훅 (`127.0.0.1:47821`)** — AI 에이전트나 빌드가 완료되면 자동으로 첫 도미노를 쓰러뜨립니다 (`curl -s -X POST "http://127.0.0.1:47821/trigger?auto=1"`). 팝오버 원클릭 `curl 복사` 및 브라우저 CSRF(`Origin`) 차단을 지원합니다.
  - **코스 JSON 복사 / 불러오기** — 화면 정규화 좌표 기반의 코스 청사진 JSON을 클립보드로 저장·공유합니다.
- **물리, 사운드 및 창 연동 컨트롤**
  - 중력 및 속도 프리셋: **Earth (1G)**, **Moon (0.2G)**, **Slow Motion (0.35x)**, 점프·포털·피니시 순간 **자동 슬로우모션** 하이라이트.
  - 창 이동 반응 모드: **Attach** (창을 옮기면 위 도미노가 함께 이동) / **Inertia** (창을 움직여 관성으로 도미노를 밀어냄).
  - **음계 도미노 (`♪ 음계`)** — 기본 타격음과 상승하는 C-메이저 펜타토닉 마림바 음계 모드를 자유롭게 전환합니다.
  - **Replay** — 스냅샷 기반 즉시 복원으로 모든 도미노와 장치를 원래 위치로 되돌립니다.
- **네이티브 메뉴바 경험**
  - 대기·배치·낙하 상태를 반영하는 애니메이션 메뉴바 아이콘 (macOS 라이트/다크 메뉴바 자동 대응).
  - macOS 네이티브 `NSVisualEffectView` Vibrancy 반투명 팝오버, 시스템 라이트/다크 모드 실시간 동기화, 영어/한국어 UI 다국어 지원, 설정 자동 저장, Web Audio 프로시저럴 타격음/음계 사운드.

---

## 조작법 및 단축키

| 동작 | 기본 입력 |
| --- | --- |
| 도미노 / 장치 배치 | `⌃⌥` (`Control + Option`) 누른 채 좌클릭 / 드래그 |
| 도미노 밀기 (넘어뜨리기) | 트리거 키 누른 채 우클릭 드래그 |
| 항목 지우기 | 조작 상태에서 `⇧` (`Shift`) 누르기 (`⌃⇧` 트리거 사용 시 `⌥`) |
| 방향 전환 (구슬 / 경사로 / 트램펄린 / 포털) | 조작 상태에서 `R` 키(비포커스 상태에서도 동작) 또는 마우스 휠 스크롤 |
| 배치 모드 고정 토글 | `⌘⇧D` |
| 리플레이 (스냅샷 복원) | `⌘⇧R` |
| 모든 항목 지우기 | `⌘⇧C` |

> 배치 트리거 단축키는 메뉴바 팝오버에서 커스터마이징할 수 있으며(`⌃⌥`, `⌥`, `⌃⇧`, `⌘⌥`, 또는 `⌘⇧D` 토글 전용) 자동으로 저장됩니다.

---

## 동작 원리

- **실시간 멀티 모니터 창 추적 및 Z-order 클리핑** (`src-tauri/src/window_tracker.rs`, `platform/`) — macOS CoreGraphics / Windows 가상 데스크톱(HiDPI 스케일링 및 `DWMWA_CLOAKED` 필터 포함)으로 모든 활성 디스플레이 영역을 통합하고, 모니터 핫플러그 시 오버레이를 자동 리사이즈하며 앞 창에 가려진 구간을 제거해 콜라이더를 생성합니다.
- **60fps Rapier2D 물리 엔진** (`src-tauri/src/physics.rs`) — Rust에서 강체 도미노, 구슬, 경사로, 트램펄린, 회전축 시소·풍차, 쌍으로 연결된 센서 포털, 피니시 벨을 시뮬레이션하며 자동 코스 배치, 정규화 코스 JSON 복사/불러오기, 자동 슬로우모션 하이라이트, `Attach` / `Inertia` 창 이동 연동을 처리합니다.
- **로컬 루프백 트리거 웹훅** (`src-tauri/src/webhook.rs`) — 경량 `127.0.0.1` HTTP 서버(`POST /trigger`, `/auto`, `/replay`, `/clear`, `GET /status`, `/health`)를 제공하며 `Origin` 헤더 차단으로 브라우저 CSRF를 방지해 CLI·AI 에이전트 훅에서 안전하게 연쇄 반응을 트리거합니다.
- **클릭 투과(Click-Through) 안전 오버레이** (`src-tauri/src/lib.rs`, `src/overlay.ts`) — 평소에는 항상 위 투명 오버레이가 클릭을 그대로 통과시켜 작업을 방해하지 않으며, 트리거 키를 누르거나 배치 모드를 켰을 때만 입력을 받습니다.
- **프로시저럴 Web Audio 사운드** (`src/audio.ts`) — 외부 오디오 파일 없이 도미노 타격음, 상승하는 펜타토닉 음계(`♪ 음계`), 구슬 충돌음, 트램펄린 스프링, 포털 워프, 피니시 벨 하모닉 차임을 실시간으로 합성합니다.

---

## 소스에서 직접 빌드

### 사전 요구 사항

- [Node.js](https://nodejs.org/) 및 [pnpm](https://pnpm.io/)
- [Rust toolchain](https://www.rust-lang.org/tools/install) (Edition 2021)
- [Tauri 2 플랫폼 요구 사항](https://v2.tauri.app/start/prerequisites/) (macOS의 경우 Xcode Command Line Tools)

### 개발 실행

```bash
# 프론트엔드 의존성 설치
pnpm install

# 개발 모드로 데스크톱 앱 실행
pnpm tauri dev
```

### 빌드 및 테스트

```bash
# 타입 체크 및 프론트엔드 빌드
pnpm build

# Rust 물리 및 모델 단위 테스트 실행
cargo test --manifest-path src-tauri/Cargo.toml

# 로컬 미서명 데스크톱 번들 빌드 (업데이터 서명 키 제외)
pnpm tauri:build:local

# 버전 동기화, 태그 생성 및 GitHub Releases 배포 (docs/RELEASE.md 참고)
pnpm release 0.2.0
```

---

<details>
<summary><strong>프로젝트 구조 및 내비게이션 맵</strong> (기여자용)</summary>

### 프로젝트 구조

```text
winmino/
├── AGENTS.md               # 에이전트 헌법 및 거버넌스 규칙
├── LICENSE                 # MIT 라이선스
├── README.md               # 영문 문서 및 내비게이션 맵
├── README.ko.md            # 한국어 문서 및 내비게이션 맵
├── .github/workflows/      # GitHub Actions CI (ci.yml) 및 Release (release.yml)
├── index.html              # 투명 클릭 투과 오버레이 엔트리 및 HUD
├── popover.html            # 네이티브 스타일 메뉴바 팝오버 마크업
├── assets/                 # 앱 아이콘 마스터, README 배너, 멀티 윈도우 데모 (GIF/MP4)
├── scripts/
│   └── release.mjs         # SemVer 버전 동기화 및 릴리즈 태그 헬퍼
├── docs/
│   ├── STATUS.md           # 검증된 상태 기준선, 블로커, 마일스톤, 삭제 금지/제거 구역
│   ├── DECISIONS.md        # 주요 아키텍처/UX 결정 기록 및 의도적 제거 이력
│   └── RELEASE.md          # GitHub Releases 및 자동 업데이트 설정 가이드
├── src/                    # 프론트엔드 오버레이 캔버스, 오디오 합성, 팝오버 UI
│   ├── overlay.ts          # 2D 캔버스 렌더러, 고스트/궤적 프리뷰, 입력 처리
│   ├── popover.ts          # 메뉴바 팝오버 컨트롤 및 IPC 바인딩
│   ├── updater.ts          # 앱 내 자동 업데이트 확인, 다운로드 진행률, 재실행
│   ├── popover.css         # 시스템 라이트/다크 네이티브 macOS 팝오버 스타일
│   ├── i18n.ts             # JSON 로케일 로더 및 DOM 번역 헬퍼
│   ├── theme.ts            # OS 라이트/다크 테마 실시간 동기화
│   ├── locales/            # 번들된 UI 번역 JSON (en.json, ko.json)
│   ├── audio.ts            # 프로시저럴 Web Audio 타격 및 배치 사운드
│   └── types.ts            # 공유 TypeScript IPC 및 배치 아이템 스펙
└── src-tauri/              # Rust 백엔드 및 Tauri v2 호스트
    ├── tauri.conf.json     # 오버레이 및 팝오버 창 설정
    ├── icons/              # macOS (.icns), Windows (.ico), PNG 앱 아이콘
    └── src/
        ├── lib.rs          # Tauri 커맨드, 글로벌 단축키, 60fps 루프
        ├── models.rs       # 공유 serde 타입, 단축키, PlaceableKind 스펙
        ├── physics.rs      # Rapier2D 월드, 장치, 자동 배치, 코스 JSON, 리플레이
        ├── webhook.rs      # CLI/에이전트 훅용 루프백 HTTP 트리거 서버 (127.0.0.1)
        ├── window_tracker.rs # Z-order 창 경계 클리핑 및 이동 속도 추적
        ├── tray.rs         # 애니메이션 메뉴바 트레이 아이콘 및 팝오버 앵커
        ├── settings.rs     # 영구 JSON 설정 저장소
        └── platform/       # macOS (CoreGraphics) 및 Windows (DWM) 프로바이더
```

### 내비게이션 및 검증 맵

| 작업 | 담당 파일 | 검증 명령 |
| --- | --- | --- |
| 물리, 장치, 자동 배치, 코스 JSON 수정 | `src-tauri/src/physics.rs`, `src-tauri/src/models.rs` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| 로컬 HTTP 트리거 웹훅 수정 | `src-tauri/src/webhook.rs`, `src-tauri/src/lib.rs` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| 트리거 단축키 또는 설정 저장 변경 | `src-tauri/src/models.rs`, `src-tauri/src/settings.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/platform/` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| 창 경계 감지 / Z-order 클리핑 조정 | `src-tauri/src/window_tracker.rs`, `src-tauri/src/platform/` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| 오버레이 렌더링, HUD, 궤적 프리뷰 수정 | `src/overlay.ts`, `index.html`, `src/types.ts` | `npx tsc --noEmit && pnpm build` |
| 프로시저럴 Web Audio 사운드 수정 | `src/audio.ts` | `npx tsc --noEmit && pnpm build` |
| 메뉴바 팝오버 UI, 다국어, 테마, 트레이 수정 | `popover.html`, `src/popover.css`, `src/popover.ts`, `src/i18n.ts`, `src/theme.ts`, `src/locales/`, `src-tauri/src/tray.rs`, `src-tauri/tauri.conf.json` | `npx tsc --noEmit && pnpm build` |
| 릴리즈, GitHub Actions, 자동 업데이트 설정 | `.github/workflows/release.yml`, `.github/workflows/ci.yml`, `scripts/release.mjs`, `src/updater.ts`, `docs/RELEASE.md`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json` | `pnpm release 0.2.0 --dry-run` & `cargo test --manifest-path src-tauri/Cargo.toml` |
| 현재 상태, 블로커, 제거 구역 확인 | `docs/STATUS.md` | `cargo test`, `clippy`, `pnpm build` 결과와 대조 |
| 과거 설계 결정 및 제거 이력 검토 | `docs/DECISIONS.md` | 참조 소스 파일과 교차 검증 |

</details>

---

## 라이선스

Winmino는 [MIT 라이선스](./LICENSE)로 배포됩니다.
