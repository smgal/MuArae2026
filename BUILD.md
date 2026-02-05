# 빌드 가이드

## 프로젝트 구조

```
PlanModeTest/              # Git 저장소 루트
└── avej-game/             # Rust + Bevy 게임 프로젝트
    ├── Cargo.toml
    ├── src/
    └── ...
```

## 빌드 및 실행 명령어

### 1. 프로젝트 루트에서 시작

```bash
# 프로젝트 루트로 이동
cd /Users/user/_GIT/PlanModeTest

# avej-game 디렉토리로 이동
cd avej-game
```

### 2. 빌드

```bash
# 디버그 빌드
cargo build

# 릴리즈 빌드 (최적화)
cargo build --release
```

### 3. 실행

```bash
# 디버그 모드로 실행
cargo run

# 릴리즈 모드로 실행
cargo run --release
```

## 한 줄 명령어 (프로젝트 루트에서)

```bash
# 빌드
cd avej-game && cargo build

# 실행
cd avej-game && cargo run

# 릴리즈 빌드
cd avej-game && cargo build --release

# 릴리즈 실행
cd avej-game && cargo run --release
```

## 유용한 명령어

### 코드 포맷팅
```bash
cd avej-game && cargo fmt
```

### 린터 실행 (코드 품질 검사)
```bash
cd avej-game && cargo clippy
```

### 테스트 실행
```bash
cd avej-game && cargo test
```

### 빌드 캐시 정리
```bash
cd avej-game && cargo clean
```

### 의존성 업데이트
```bash
cd avej-game && cargo update
```

## 현재 프로젝트 상태

- **프로젝트 루트**: `/Users/user/_GIT/PlanModeTest/`
- **Rust 프로젝트**: `/Users/user/_GIT/PlanModeTest/avej-game/`
- **Rust 버전**: 1.93.0 (필요)
- **Bevy 버전**: 0.18.0
- **빌드 상태**: ✅ 성공
- **실행 상태**: ✅ 정상

## 빠른 참조

```bash
# 가장 자주 사용하는 명령어
cd /Users/user/_GIT/PlanModeTest/avej-game && cargo run
```
