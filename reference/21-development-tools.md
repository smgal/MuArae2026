# C# + Godot 개발 도구 가이드

## 개발 도구 구성

C# + Godot 개발은 **두 가지 주요 도구**를 함께 사용합니다:

1. **Godot 에디터** (필수) - 게임 엔진 및 씬 편집
2. **C# IDE** (필수) - 코드 작성 및 디버깅

## 필수 도구

### 1. Godot 에디터

#### 다운로드 및 설치
- **공식 사이트**: https://godotengine.org/download
- **버전**: Godot 4.3+ (안정 버전)
- **플랫폼**: Windows, macOS, Linux 모두 지원
- **크기**: 약 50-100MB (가벼움)

#### 주요 기능
- **씬 에디터**: 시각적으로 씬 구성
- **타일맵 에디터**: 타일맵 편집 (AVEJ에 중요!)
- **애니메이션 에디터**: 애니메이션 제작
- **리소스 관리**: 이미지, 사운드 등 리소스 관리
- **실행 및 디버깅**: 게임 실행 및 기본 디버깅

#### 특징
- **무료**: 완전 무료, 상업적 사용 가능
- **가벼움**: Unity보다 훨씬 가벼움
- **포터블**: 설치 없이 실행 가능 (선택)

### 2. C# IDE 선택

Godot는 여러 C# IDE를 지원합니다. 선택지는 다음과 같습니다:

## IDE 옵션 비교

### 옵션 1: Visual Studio 2022 (권장)

#### 장점
- **공식 지원**: Godot가 공식적으로 지원
- **강력한 IntelliSense**: 자동완성 및 코드 분석
- **디버깅**: 통합 디버거 (중단점, 변수 조사 등)
- **리팩토링**: 강력한 리팩토링 도구
- **NuGet 통합**: 패키지 관리 용이

#### 단점
- **무거움**: 설치 크기가 큼 (수 GB)
- **Windows 중심**: macOS/Linux 지원은 제한적

#### 설치
1. Visual Studio 2022 Community (무료) 다운로드
2. ".NET 데스크톱 개발" 워크로드 설치
3. Godot에서 C# 프로젝트 생성 시 자동 연결

#### Cursor와의 관계
- **Cursor는 Visual Studio를 기반으로 함**
- Cursor에서도 Visual Studio 확장 사용 가능
- 하지만 Godot C# 프로젝트는 Visual Studio가 더 적합

### 옵션 2: JetBrains Rider

#### 장점
- **크로스 플랫폼**: Windows, macOS, Linux 모두 지원
- **강력한 기능**: Visual Studio보다 더 많은 기능
- **빠른 성능**: 가벼우면서도 강력함
- **Unity 지원**: Unity 개발 경험이 있다면 익숙함

#### 단점
- **유료**: 개인 사용은 무료, 상업적 사용은 유료
- **학습 곡선**: Visual Studio와 다른 UI

#### 설치
1. Rider 다운로드 (평가판 또는 라이선스)
2. Godot C# 프로젝트 열기
3. 자동으로 프로젝트 인식

### 옵션 3: Visual Studio Code

#### 장점
- **가벼움**: 매우 가벼운 에디터
- **무료**: 완전 무료
- **확장성**: 확장 프로그램으로 기능 추가
- **크로스 플랫폼**: 모든 플랫폼 지원

#### 단점
- **기능 제한**: Visual Studio/Rider보다 기능 제한적
- **디버깅**: 기본 디버깅은 가능하지만 제한적
- **설정 필요**: 확장 프로그램 설치 및 설정 필요

#### 필요한 확장 프로그램
- **C# Dev Kit** (Microsoft)
- **C#** (Microsoft)
- **Godot Tools** (필요시)

#### 설치
1. VS Code 다운로드
2. C# 확장 프로그램 설치
3. Godot 프로젝트 폴더 열기

### 옵션 4: Cursor (질문하신 도구)

#### Cursor란?
- **AI 기반 코드 에디터**: VS Code 기반
- **ChatGPT 통합**: 코드 작성 도움
- **코드 자동완성**: AI 기반 제안

#### Cursor로 Godot 개발 가능한가?

**답: 가능하지만 권장하지 않음**

##### 가능한 이유
- VS Code 기반이므로 VS Code 확장 프로그램 사용 가능
- C# 확장 프로그램 설치 가능
- 기본적인 코드 작성은 가능

##### 권장하지 않는 이유
1. **Godot 통합 부족**
   - Godot 에디터와의 통합이 제한적
   - 씬 파일 편집 불가
   - 디버깅 연결 복잡

2. **IDE 기능 부족**
   - Visual Studio/Rider의 강력한 기능 부재
   - IntelliSense가 제한적
   - 리팩토링 도구 부족

3. **워크플로우 복잡**
   - Godot 에디터와 Cursor를 번갈아 사용해야 함
   - 동기화 문제 가능

#### Cursor 사용 시나리오
- **보조 도구로 사용**: 간단한 스크립트 편집
- **AI 도움 필요 시**: 코드 생성 도움
- **메인 IDE는 Visual Studio/Rider 사용**: 디버깅 및 주요 개발

## 실제 개발 워크플로우

### 표준 워크플로우

```
1. Godot 에디터 열기
   └─ 씬 편집 (시각적)
   └─ 노드 추가/편집
   └─ 리소스 임포트

2. C# 스크립트 생성
   └─ Godot에서 스크립트 생성
   └─ Visual Studio/Rider에서 자동 열림

3. 코드 작성
   └─ Visual Studio/Rider에서 코딩
   └─ IntelliSense로 자동완성
   └─ Godot API 자동 인식

4. 디버깅
   └─ Visual Studio/Rider에서 중단점 설정
   └─ Godot에서 실행
   └─ 디버거 연결

5. 테스트
   └─ Godot 에디터에서 실행
   └─ 결과 확인
```

### Cursor를 사용하는 경우

```
1. Godot 에디터 열기
   └─ 씬 편집

2. Cursor에서 스크립트 편집
   └─ AI 도움으로 코드 작성
   └─ 기본 편집 기능 사용

3. Godot으로 돌아가기
   └─ 실행 및 테스트
   └─ 디버깅은 Godot 내장 디버거 사용
```

## 추천 개발 환경 설정

### 시나리오 1: Windows 사용자 (권장)

**도구 구성**:
- **Godot 에디터**: 4.3+
- **Visual Studio 2022 Community**: 무료
- **Cursor** (선택): 보조 도구로 사용

**설정 순서**:
1. Visual Studio 2022 Community 설치
2. ".NET 데스크톱 개발" 워크로드 설치
3. Godot 에디터 설치
4. Godot에서 C# 프로젝트 생성
5. Visual Studio에서 자동으로 프로젝트 열림

### 시나리오 2: macOS/Linux 사용자

**도구 구성**:
- **Godot 에디터**: 4.3+
- **JetBrains Rider**: 평가판 또는 라이선스
- **또는 VS Code**: 무료 옵션

**설정 순서**:
1. Rider 또는 VS Code 설치
2. C# 확장 프로그램 설치 (VS Code인 경우)
3. Godot 에디터 설치
4. Godot에서 C# 프로젝트 생성
5. Rider/VS Code에서 프로젝트 열기

### 시나리오 3: Cursor 선호 사용자

**도구 구성**:
- **Godot 에디터**: 4.3+ (메인)
- **Cursor**: 보조 편집기
- **Visual Studio/Rider**: 디버깅용 (선택)

**워크플로우**:
1. Godot에서 씬 편집 및 스크립트 생성
2. Cursor에서 AI 도움으로 코드 작성
3. Godot에서 실행 및 테스트
4. 복잡한 디버깅은 Visual Studio/Rider 사용

## 도구별 비교표

| 도구 | 가격 | 플랫폼 | Godot 통합 | 디버깅 | AI 기능 | 추천도 |
|------|------|--------|-----------|--------|---------|--------|
| **Visual Studio 2022** | 무료 | Windows | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ❌ | ⭐⭐⭐⭐⭐ |
| **Rider** | 유료 | 모든 | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ❌ | ⭐⭐⭐⭐ |
| **VS Code** | 무료 | 모든 | ⭐⭐⭐ | ⭐⭐⭐ | ❌ | ⭐⭐⭐ |
| **Cursor** | 유료 | 모든 | ⭐⭐ | ⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐ |

## 실제 사용 예시

### Visual Studio 2022 사용 시

```csharp
// Player.cs
public partial class Player : CharacterBody2D
{
    // Visual Studio의 IntelliSense가 자동으로
    // Godot API를 인식하고 자동완성 제공
    
    public override void _Ready()
    {
        // GetNode 자동완성
        var sprite = GetNode<AnimatedSprite2D>("Sprite2D");
    }
}
```

**장점**:
- `GetNode`, `GD.Print` 등 Godot API 자동완성
- 타입 체크
- 중단점 디버깅
- 리팩토링 도구

### Cursor 사용 시

```csharp
// Cursor의 AI가 코드 생성 도움
// 하지만 Godot API 인식은 제한적
```

**제한사항**:
- Godot API 자동완성이 제한적
- 디버깅 기능 부족
- 씬 파일 편집 불가

## 최종 권장사항

### 메인 개발 도구

**Windows**: **Visual Studio 2022 Community** (무료, 최고의 통합)  
**macOS/Linux**: **JetBrains Rider** (유료) 또는 **VS Code** (무료)

### 보조 도구

**Cursor**: 
- AI 도움으로 코드 작성 시 사용
- 복잡한 로직 작성 시 활용
- 하지만 메인 IDE는 Visual Studio/Rider 사용 권장

### Unity는?

**Unity는 사용하지 않습니다!**

- Unity와 Godot는 **완전히 다른 게임 엔진**
- Unity로 Godot 프로젝트를 개발할 수 없음
- Godot는 자체 에디터가 있음

## 요약

**C# + Godot 개발에 필요한 도구**:

1. **Godot 에디터** (필수) - 게임 엔진
2. **Visual Studio 2022** 또는 **Rider** (권장) - 코드 작성
3. **Cursor** (선택) - AI 도움, 보조 도구

**Unity는 사용하지 않습니다!** Godot는 자체 에디터가 있는 독립적인 게임 엔진입니다.
