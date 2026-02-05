# 포팅 전략 및 마이그레이션 계획

## 개요

AVEJ 게임을 Delphi/Pascal에서 Godot + C#으로 포팅하기 위한 단계별 전략을 수립합니다.

## 포팅 원칙

### 1. 점진적 포팅
- 한 번에 모든 것을 포팅하지 않고 단계적으로 진행
- 각 단계마다 테스트 가능한 상태 유지

### 2. 기능 우선순위
- 핵심 기능부터 포팅
- 부가 기능은 나중에

### 3. 데이터 보존
- 기존 게임 데이터 구조 최대한 보존
- 호환성 유지

### 4. 코드 재사용
- 가능한 한 로직 재사용
- Godot 기능 활용

## 포팅 단계

### Phase 1: 프로토타입 (2-3주)

#### 목표
- 기본 게임 루프 구현
- 타일맵 렌더링
- 플레이어 기본 이동

#### 작업 내용

**1.1 프로젝트 설정**
- [ ] Godot 4.x 프로젝트 생성
- [ ] C# 프로젝트 설정
- [ ] 기본 디렉토리 구조 생성
- [ ] 리소스 파일 준비

**1.2 기본 씬 구성**
- [ ] Main.tscn 생성
- [ ] Game.tscn 생성
- [ ] 기본 노드 구조 설정

**1.3 타일맵 시스템**
- [ ] 타일 이미지 임포트
- [ ] TileMap 노드 설정
- [ ] 맵 데이터 로더 구현
- [ ] 기본 맵 1개 로딩

**1.4 플레이어 기본**
- [ ] Player 씬 생성
- [ ] 기본 이동 구현
- [ ] 방향 전환 구현
- [ ] 충돌 감지

**1.5 카메라**
- [ ] Camera2D 설정
- [ ] 플레이어 추적

**검증 기준**
- ✅ 맵이 화면에 표시됨
- ✅ 플레이어가 방향키로 이동함
- ✅ 벽에 충돌함

### Phase 2: 핵심 게임플레이 (3-4주)

#### 목표
- 이벤트 시스템 구현
- 대화 시스템 기본
- 맵 전환

#### 작업 내용

**2.1 이벤트 시스템**
- [ ] EventManager 구현
- [ ] 이벤트 데이터 로딩
- [ ] On 이벤트 처리
- [ ] Open 이벤트 처리
- [ ] Read 이벤트 처리
- [ ] Search 이벤트 처리

**2.2 대화 시스템**
- [ ] DialogueBox UI 구현
- [ ] 텍스트 표시
- [ ] 키워드 처리 기본
- [ ] NPC 대화 기본

**2.3 맵 전환**
- [ ] 맵 전환 시스템
- [ ] 계단 처리
- [ ] 플레이어 위치 저장/복원

**2.4 포커스 시스템**
- [ ] Look 포커스 구현
- [ ] Search 포커스 구현
- [ ] Talk 포커스 구현

**검증 기준**
- ✅ 이벤트가 정상 작동함
- ✅ 대화가 표시됨
- ✅ 맵 전환이 정상 작동함

### Phase 3: 게임 시스템 완성 (3-4주)

#### 목표
- 인벤토리 시스템
- 아이템 시스템
- 저장/로드

#### 작업 내용

**3.1 인벤토리**
- [ ] Inventory 클래스 구현
- [ ] 아이템 추가/제거
- [ ] 인벤토리 UI
- [ ] 아이템 사용

**3.2 아이템 시스템**
- [ ] Item 클래스 구현
- [ ] 아이템 데이터베이스
- [ ] 책/메모 시스템
- [ ] 아이템 이름 시스템

**3.3 저장/로드**
- [ ] SaveManager 구현
- [ ] 게임 상태 저장
- [ ] 게임 상태 로드
- [ ] 저장 파일 검증

**3.4 NPC 시스템**
- [ ] NPC 클래스 구현
- [ ] NPC AI 기본
- [ ] NPC 대화 확장

**검증 기준**
- ✅ 인벤토리가 정상 작동함
- ✅ 아이템을 획득/사용할 수 있음
- ✅ 게임을 저장/로드할 수 있음

### Phase 4: 한글 및 UI (2-3주)

#### 목표
- 한글 입력 구현
- 한글 렌더링
- UI 완성

#### 작업 내용

**4.1 한글 입력**
- [ ] IMEHandler 구현
- [ ] 한글 조합 처리
- [ ] 입력 영역 UI
- [ ] 커서 표시

**4.2 한글 렌더링**
- [ ] 한글 폰트 설정
- [ ] 텍스트 렌더링
- [ ] 텍스트 영역 구현

**4.3 UI 완성**
- [ ] 상태 영역 구현
- [ ] 텍스트 영역 완성
- [ ] 입력 영역 완성
- [ ] UI 스타일링

**검증 기준**
- ✅ 한글 입력이 정상 작동함
- ✅ 한글이 정상 표시됨
- ✅ UI가 완성됨

### Phase 5: 완성도 향상 (2-3주)

#### 목표
- 모든 맵 포팅
- 모든 이벤트 포팅
- 최적화
- 버그 수정

#### 작업 내용

**5.1 맵 포팅**
- [ ] 모든 맵 데이터 변환
- [ ] 맵별 이벤트 포팅
- [ ] 맵별 NPC 포팅
- [ ] 맵 테스트

**5.2 이벤트 포팅**
- [ ] 모든 이벤트 로직 포팅
- [ ] 이벤트 테스트
- [ ] 버그 수정

**5.3 최적화**
- [ ] 렌더링 최적화
- [ ] 메모리 최적화
- [ ] 로딩 시간 최적화

**5.4 테스트**
- [ ] 전체 게임플레이 테스트
- [ ] 버그 수정
- [ ] 성능 테스트

**검증 기준**
- ✅ 모든 맵이 정상 작동함
- ✅ 모든 이벤트가 정상 작동함
- ✅ 성능이 양호함

## 데이터 마이그레이션

### 맵 데이터 변환

#### 변환 스크립트

```csharp
// Pascal 맵 데이터를 JSON으로 변환
public class MapDataConverter
{
    public MapData ConvertFromPascal(string[] pascalMapData)
    {
        var mapData = new MapData();
        mapData.Height = pascalMapData.Length;
        mapData.Width = pascalMapData.Max(s => s.Length);
        mapData.Tiles = new int[mapData.Width, mapData.Height];
        
        for (int y = 0; y < pascalMapData.Length; y++)
        {
            var line = pascalMapData[y];
            for (int x = 0; x < line.Length; x++)
            {
                mapData.Tiles[x, y] = CharToTileId(line[x]);
            }
        }
        
        return mapData;
    }
    
    private int CharToTileId(char c)
    {
        // 문자를 타일 ID로 변환
        return c switch
        {
            ' ' => TileId.Floor,
            '+' => TileId.Wall,
            '*' => TileId.DoorClose,
            // ...
            _ => TileId.Floor
        };
    }
}
```

### 이벤트 데이터 변환

```csharp
public class EventDataConverter
{
    public List<MapEventData> ConvertFromPascal(TMapEventDesc[] pascalEvents)
    {
        return pascalEvents.Select(e => new MapEventData
        {
            Position = new Vector2I(e.pos.x, e.pos.y),
            Type = ConvertEventType(e.eventType),
            EventId = e.id,
            Flag = e.flag
        }).ToList();
    }
}
```

## 코드 포팅 가이드

### Pascal → C# 변환

#### 클래스 변환

**Pascal:**
```pascal
TPlayer = class
  m_pos: TPoint;
  procedure Move(dx, dy: integer);
end;
```

**C#:**
```csharp
public partial class Player : CharacterBody2D
{
    public Vector2 Position { get; set; }
    
    public void Move(Vector2 direction)
    {
        // 구현
    }
}
```

#### 레코드 변환

**Pascal:**
```pascal
TItem = record
  itemId: longword;
  aux1: longword;
  aux2: longword;
end;
```

**C#:**
```csharp
public class Item
{
    public int ItemId { get; set; }
    public int Aux1 { get; set; }
    public int Aux2 { get; set; }
}
```

#### 함수 포인터 변환

**Pascal:**
```pascal
TFnTalkProc = procedure(personalId: integer; const question: widestring);
```

**C#:**
```csharp
public delegate void TalkProc(int personalId, string question);
// 또는
public Action<int, string> TalkProc;
```

## 테스트 전략

### 단위 테스트

```csharp
[Test]
public void TestPlayerMove()
{
    var player = new Player();
    var initialPos = player.Position;
    player.Move(new Vector2(1, 0));
    Assert.AreEqual(initialPos + new Vector2(1, 0), player.Position);
}
```

### 통합 테스트

- 맵 로딩 테스트
- 이벤트 처리 테스트
- 저장/로드 테스트

### 게임플레이 테스트

- 전체 게임 플레이
- 모든 맵 탐험
- 모든 이벤트 테스트

## 리스크 관리

### 기술적 리스크

**리스크**: 한글 입력 구현 복잡도
- **대응**: Godot의 InputEventText 활용
- **대안**: 시스템 IME 활용

**리스크**: 성능 이슈
- **대응**: 프로파일링 및 최적화
- **대안**: 렌더링 최적화 기법 적용

### 일정 리스크

**리스크**: 예상보다 오래 걸림
- **대응**: 단계별 마일스톤 설정
- **대안**: 기능 축소 고려

### 데이터 리스크

**리스크**: 데이터 변환 오류
- **대응**: 변환 스크립트 테스트
- **대안**: 수동 검증

## 성공 기준

### 기능적 기준
- ✅ 모든 핵심 기능이 작동함
- ✅ 모든 맵이 정상 작동함
- ✅ 저장/로드가 정상 작동함

### 성능 기준
- ✅ 60 FPS 유지
- ✅ 로딩 시간 3초 이내
- ✅ 메모리 사용량 합리적

### 품질 기준
- ✅ 버그 최소화
- ✅ 코드 품질 양호
- ✅ 문서화 완료
