# AVEJ 게임 포팅 프로젝트

2005년 Delphi/Pascal로 제작된 AVEJ 게임을 Rust + Bevy Engine으로 포팅하는 프로젝트입니다.

<img width="800" alt="image" src="https://github.com/user-attachments/assets/67a1b0f3-56c8-4971-b0c4-533bea7e9326" />

## 프로젝트 구조

```
PlanModeTest/
├── .gitignore              # Git 무시 파일
├── .cursor-start.md        # Cursor 시작 프롬프트 (간결 버전)
├── CURSOR_PROMPT.md        # Cursor 시작 프롬프트 (상세 버전)
├── README.md               # 이 파일
├── avej-game/              # Rust + Bevy 게임 프로젝트
│   ├── Cargo.toml
│   ├── src/
│   └── ...
├── docs/                   # 개발 문서
│   ├── 01-development-plan.md
│   ├── 02-rust-bevy-project-structure.md
│   └── README.md
└── reference/              # 초기 분석 및 결정 기록 (Read-only)
    ├── REF_win32-game-avej-prototype/  # 원본 소스 코드
    ├── 01-overview.md
    ├── DECISION.md
    └── ...
```

## 기술 스택

- **언어**: Rust
- **게임 엔진**: Bevy 0.18+
- **개발 도구**: Cursor (AI 보조)

## 빠른 시작

### Cursor 사용 시

1. 프로젝트 클론 후 Cursor에서 열기
2. `.cursor-start.md` 또는 `CURSOR_PROMPT.md` 파일의 프롬프트를 복사
3. Cursor 채팅에 붙여넣기

### 개발 시작

```bash
# 프로젝트 루트에서
cd avej-game
cargo build
cargo run
```

**빌드 가이드**: `BUILD.md` 파일 참조

자세한 내용은 `docs/README.md`를 참조하세요.

## 문서

- **핵심 요소 (필독·불변 원칙)**: `docs/00-core-pillars.md`
- **메인 화면 UI 기획서 (시안 4-3)**: `docs/ui-spec-main-screen.md`
- **개발 계획서**: `docs/01-development-plan.md`
- **프로젝트 구조**: `docs/02-rust-bevy-project-structure.md`
- **현재 코드 아키텍처**: `docs/current-architecture/README.md`
- **초기 분석**: `reference/` 디렉토리

## 테스트 실행

[MuArae2026](https://smgal.github.io/MuArae2026/)
