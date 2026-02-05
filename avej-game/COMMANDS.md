# 콘솔 명령어 가이드

## 프로젝트 구조

```
PlanModeTest/              # Git 저장소 루트
└── avej-game/             # Rust + Bevy 게임 프로젝트 (현재 디렉토리)
```

## Phase 1.1: 개발 환경 설정

### 1. Rust 설치 확인
```bash
rustc --version
cargo --version
```

### 2. Rust 업데이트 (필요시)
```bash
rustup update stable
```

### 3. 프로젝트 디렉토리로 이동

**옵션 A: 프로젝트 루트에서**
```bash
cd /Users/user/_GIT/PlanModeTest
cd avej-game
```

**옵션 B: 직접 이동**
```bash
cd /Users/user/_GIT/PlanModeTest/avej-game
```

### 4. 빌드
```bash
cargo build
```

### 5. 실행
```bash
cargo run
```

### 6. 릴리즈 빌드 (최적화)
```bash
cargo build --release
```

### 7. 릴리즈 실행
```bash
cargo run --release
```

## 유용한 명령어

### 코드 포맷팅
```bash
cargo fmt
```

### 린터 실행
```bash
cargo clippy
```

### 테스트 실행
```bash
cargo test
```

### 의존성 업데이트
```bash
cargo update
```

### 빌드 캐시 정리
```bash
cargo clean
```

## 현재 프로젝트 상태

- **프로젝트 위치**: `/Users/user/_GIT/PlanModeTest/avej-game/`
- **Rust 버전**: 1.93.0 (필요)
- **Bevy 버전**: 0.18.0
- **빌드 상태**: ✅ 성공
- **실행 상태**: ✅ 정상
