# 원본 vs 현재 프로젝트 구조 비교 분석

## 원본 프로젝트 구조 (Delphi/Pascal)

### 특징
1. **객체지향적 설계**
   - 클래스 계층 구조 (TPlayerBase -> TPlayer -> TMainPlayer/TNonPlayer)
   - 추상 클래스 사용 (CFocus, TItemBook)
   - 상속과 다형성 활용

2. **명확한 레이어 분리**
   ```
   Application Layer (mu_arae.dpr)
   ├── Game Logic Layer (UGameMain, UTileMap, UPlayer, UInventory, UFocus)
   ├── Rendering Layer (USmD3D9, USmD3D9Ex, UTextArea, USmHangul)
   ├── Input Layer (USmIme)
   ├── Resource Layer (USmResManager, UResource, UResString)
   └── Data Layer (UMapData*.pas, UBook)
   ```

3. **모듈화된 설계**
   - 각 기능별로 독립적인 Unit 파일
   - 명확한 의존성 관계
   - 단일 책임 원칙 준수

4. **중앙 집중식 게임 루프**
   - TGameMain이 모든 시스템을 관리
   - 직접적인 객체 참조
   - 상태 관리가 클래스 내부에 캡슐화

### 장점
- ✅ 명확한 책임 분리
- ✅ 객체지향적 설계로 이해하기 쉬움
- ✅ 각 모듈의 역할이 명확함
- ✅ 디버깅이 용이함 (단일 진입점)

### 단점
- ❌ 강한 결합도 (TGameMain이 모든 것을 관리)
- ❌ 테스트하기 어려움 (의존성 주입 없음)
- ❌ 확장성이 제한적 (새 시스템 추가 시 TGameMain 수정 필요)
- ❌ 멀티스레딩 어려움 (전역 상태)

## 현재 프로젝트 구조 (Rust + Bevy)

### 특징
1. **ECS 아키텍처 (Entity-Component-System)**
   - Entity: 게임 오브젝트 (ID만 가짐)
   - Component: 데이터 (Position, Player, Health 등)
   - System: 로직 (이동, 렌더링 등)

2. **Bevy 관례에 따른 구조**
   ```
   src/
   ├── core/          # 핵심 시스템 (GamePlugin, GameState, Constants)
   ├── systems/       # 게임 시스템 (이동, 렌더링, 충돌 등)
   ├── components/    # ECS 컴포넌트 (Player, NPC, Item 등)
   ├── resources/     # ECS 리소스 (MapData, GameState 등)
   ├── ui/            # UI 시스템
   └── utils/         # 유틸리티
   ```

3. **함수형/데이터 중심 설계**
   - 시스템은 순수 함수
   - 상태는 리소스로 관리
   - 컴포넌트는 데이터만 포함

4. **느슨한 결합**
   - 시스템 간 직접 참조 없음
   - Query를 통한 데이터 접근
   - 이벤트 기반 통신

### 장점
- ✅ 높은 확장성 (새 시스템 추가 용이)
- ✅ 테스트 용이 (시스템이 독립적)
- ✅ 멀티스레딩 지원 (Bevy의 병렬 실행)
- ✅ 성능 최적화 (컴포넌트 기반 캐시 효율)
- ✅ 모던 게임 엔진 관례 준수

### 단점
- ❌ 학습 곡선 (ECS 개념 이해 필요)
- ❌ 원본 구조와 차이로 포팅 시 매핑 필요
- ❌ 디버깅이 복잡할 수 있음 (시스템 분산)

## 구조 매핑 비교

| 원본 (Delphi) | 현재 (Rust + Bevy) | 매핑 방식 |
|--------------|-------------------|----------|
| `TGameMain` | `GamePlugin` + `systems/` | 게임 루프 → Bevy 시스템들로 분산 |
| `TPlayer` 클래스 | `Player` 컴포넌트 + `player_movement` 시스템 | 클래스 → 컴포넌트 + 시스템 |
| `TTileMap` 클래스 | `MapData` 리소스 + `map_renderer` 시스템 | 클래스 → 리소스 + 시스템 |
| `TInventory` 클래스 | `Inventory` 리소스 + `inventory` 시스템 | 클래스 → 리소스 + 시스템 |
| `CFocus` 클래스 계층 | `Focus` 컴포넌트 + `focus_*` 시스템들 | 클래스 계층 → 컴포넌트 + 시스템 |
| `USmD3D9` 렌더링 | Bevy 렌더링 시스템 | 직접 렌더링 → Bevy 내장 |
| `USmIme` 입력 | Bevy Input 시스템 | Windows IME → Bevy Text Input |

## 권장 사항

### ✅ 현재 구조로 진행하는 것을 권장합니다

**이유:**

1. **Bevy의 ECS 아키텍처가 적합함**
   - 게임 엔진의 표준 관례
   - 성능과 확장성 측면에서 우수
   - 원본의 객체지향 구조를 ECS로 자연스럽게 변환 가능

2. **원본 구조를 그대로 따를 필요 없음**
   - 원본은 2005년 설계 (20년 전)
   - 당시 기술 제약으로 인한 구조
   - 현대적 게임 엔진은 다른 패러다임 사용

3. **포팅의 목적**
   - 기능을 포팅하는 것이지 구조를 복제하는 것이 아님
   - Rust + Bevy의 장점을 활용해야 함
   - 원본의 로직을 이해하고 ECS로 재구현

### ⚠️ 주의사항

1. **원본 로직 이해 필수**
   - 원본의 게임 로직을 정확히 이해해야 함
   - ECS로 변환 시 로직이 분산되므로 문서화 중요

2. **단계적 포팅**
   - 한 번에 모든 것을 포팅하지 말고 단계적으로 진행
   - 각 Phase마다 테스트 및 검증

3. **참조 문서 활용**
   - `reference/` 디렉토리의 분석 문서를 적극 활용
   - 원본 구조를 이해하고 ECS로 매핑

## 결론

**현재 구조로 진행하는 것을 권장합니다.**

- Bevy의 ECS 아키텍처가 게임 개발에 적합
- 원본 구조를 그대로 따를 필요 없음
- 기능을 포팅하는 것이 목적이므로 구조는 현대적 방식으로

**추가 작업 필요:**
- 원본 로직을 ECS로 매핑하는 가이드 문서 작성
- 각 시스템별 포팅 전략 수립
- 원본과의 기능 일치성 검증 방법 정의
