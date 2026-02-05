# Godot + C# 프로젝트 구조 설계

## 개요

AVEJ 게임을 Godot 4.x + C#으로 포팅하기 위한 프로젝트 구조를 설계합니다.

## 프로젝트 디렉토리 구조

```
avej-godot/
├── .godot/                    # Godot 메타데이터 (자동 생성)
├── .vscode/                   # VS Code 설정
├── Assets/                    # 게임 에셋
│   ├── Sprites/              # 스프라이트 이미지
│   │   ├── Tiles/           # 타일 이미지
│   │   ├── Characters/      # 캐릭터 스프라이트
│   │   ├── Objects/         # 오브젝트 스프라이트
│   │   └── UI/              # UI 스프라이트
│   ├── Fonts/               # 폰트 파일
│   │   └── Korean/          # 한글 폰트
│   ├── Audio/               # 오디오 파일
│   │   ├── Music/
│   │   └── SFX/
│   └── Data/                # 게임 데이터
│       ├── Maps/            # 맵 데이터 (JSON)
│       ├── Events/          # 이벤트 데이터
│       ├── Dialogues/       # 대화 데이터
│       └── Items/            # 아이템 데이터
├── Scenes/                   # Godot 씬 파일
│   ├── Main.tscn            # 메인 씬
│   ├── Game.tscn            # 게임 씬
│   ├── UI/                  # UI 씬
│   │   ├── Inventory.tscn
│   │   ├── Dialogue.tscn
│   │   └── BookReader.tscn
│   └── Maps/                # 맵 씬
│       ├── Map01.tscn
│       └── ...
├── Scripts/                  # C# 스크립트
│   ├── Core/                # 핵심 시스템
│   │   ├── GameManager.cs
│   │   ├── MapManager.cs
│   │   ├── EventManager.cs
│   │   └── SaveManager.cs
│   ├── Player/              # 플레이어 시스템
│   │   ├── Player.cs
│   │   ├── PlayerController.cs
│   │   ├── NPC.cs
│   │   └── PlayerAbility.cs
│   ├── Inventory/           # 인벤토리 시스템
│   │   ├── Inventory.cs
│   │   ├── Item.cs
│   │   └── ItemDatabase.cs
│   ├── Dialogue/            # 대화 시스템
│   │   ├── DialogueSystem.cs
│   │   ├── DialogueBox.cs
│   │   └── IMEHandler.cs
│   ├── Map/                 # 맵 시스템
│   │   ├── TileMap.cs
│   │   ├── TileMapRenderer.cs
│   │   ├── MapEvent.cs
│   │   └── MapLoader.cs
│   ├── UI/                  # UI 시스템
│   │   ├── TextArea.cs
│   │   ├── InputArea.cs
│   │   └── StatusArea.cs
│   └── Utils/               # 유틸리티
│       ├── MathUtils.cs
│       ├── StringUtils.cs
│       └── FileUtils.cs
├── addons/                  # Godot 애드온
│   └── (필요한 애드온)
├── project.godot            # Godot 프로젝트 설정
├── Avej.csproj             # C# 프로젝트 파일
└── README.md               # 프로젝트 문서
```

## Godot 씬 구조

### 메인 씬 (Main.tscn)

```
Main (Node2D)
├── GameManager (Node) - GameManager.cs
├── MapManager (Node2D) - MapManager.cs
│   └── TileMapLayer (TileMap)
├── PlayerManager (Node2D) - PlayerManager.cs
│   └── Players (Node2D)
│       └── MainPlayer (CharacterBody2D) - Player.cs
├── UIManager (CanvasLayer) - UIManager.cs
│   ├── TextArea (Control) - TextArea.cs
│   ├── InputArea (Control) - InputArea.cs
│   └── StatusArea (Control) - StatusArea.cs
└── Camera2D
```

### 게임 씬 (Game.tscn)

```
Game (Node2D)
├── World (Node2D)
│   ├── TileMap (TileMap)
│   ├── Objects (Node2D)
│   └── NPCs (Node2D)
├── Player (CharacterBody2D)
└── UI (CanvasLayer)
```

## C# 클래스 구조

### 핵심 시스템

#### GameManager.cs

```csharp
public partial class GameManager : Node
{
    public enum GameMode
    {
        Game,
        Inventory,
        ReadBook,
        PressAnyKey
    }
    
    public GameMode CurrentMode { get; private set; }
    public MapManager MapManager { get; private set; }
    public PlayerManager PlayerManager { get; private set; }
    public UIManager UIManager { get; private set; }
    public EventManager EventManager { get; private set; }
    
    public override void _Ready()
    {
        // 초기화
    }
    
    public override void _Process(double delta)
    {
        // 게임 루프
    }
}
```

#### MapManager.cs

```csharp
public partial class MapManager : Node2D
{
    private TileMap _tileMap;
    private MapData _currentMap;
    private Dictionary<int, MapData> _loadedMaps;
    
    public void LoadMap(int mapId)
    {
        // 맵 로딩
    }
    
    public bool IsMoveable(Vector2I tilePos)
    {
        // 이동 가능 여부 체크
    }
    
    public void CheckOnEvent(Vector2I tilePos)
    {
        // On 이벤트 체크
    }
}
```

#### EventManager.cs

```csharp
public partial class EventManager : Node
{
    private Dictionary<Vector2I, List<MapEvent>> _events;
    private List<TimeEvent> _timeEvents;
    
    public void RegisterEvent(Vector2I pos, MapEvent evt)
    {
        // 이벤트 등록
    }
    
    public void CheckTimeEvents(uint tick)
    {
        // 시간 이벤트 체크
    }
}
```

### 플레이어 시스템

#### Player.cs

```csharp
public partial class Player : CharacterBody2D
{
    public enum FaceDir
    {
        Down,
        Right,
        Up,
        Left
    }
    
    public FaceDir FaceDirection { get; private set; }
    public PlayerAbility Ability { get; private set; }
    public PlayerParameter Parameter { get; private set; }
    public string PlayerName { get; set; }
    
    public override void _Ready()
    {
        // 초기화
    }
    
    public override void _PhysicsProcess(double delta)
    {
        // 물리 업데이트
    }
    
    public bool Move(Vector2 direction)
    {
        // 이동 처리
    }
}
```

#### PlayerController.cs

```csharp
public partial class PlayerController : Node
{
    private Player _player;
    
    public override void _Input(InputEvent @event)
    {
        // 입력 처리
    }
    
    private void HandleMovement()
    {
        // 이동 입력 처리
    }
}
```

### 인벤토리 시스템

#### Inventory.cs

```csharp
public class Inventory
{
    private List<InventoryItem> _items;
    private const int MaxItems = 50;
    
    public bool AddItem(Item item, int count = 1)
    {
        // 아이템 추가
    }
    
    public bool RemoveItem(Item item)
    {
        // 아이템 제거
    }
    
    public bool HasItem(Item item)
    {
        // 아이템 검색
    }
}
```

#### Item.cs

```csharp
public class Item
{
    public int ItemId { get; set; }
    public int Aux1 { get; set; }
    public int Aux2 { get; set; }
    
    public ItemType Type { get; set; }
    public string Name { get; set; }
}

public enum ItemType
{
    None,
    Key,
    Book,
    Poster,
    Memo,
    // ...
}
```

### 대화 시스템

#### DialogueSystem.cs

```csharp
public partial class DialogueSystem : Node
{
    private DialogueBox _dialogueBox;
    private IMEHandler _imeHandler;
    
    public void StartDialogue(int npcId)
    {
        // 대화 시작
    }
    
    public void ProcessInput(string input)
    {
        // 입력 처리
    }
}
```

#### IMEHandler.cs

```csharp
public partial class IMEHandler : Node
{
    public string CompleteString { get; private set; }
    public string CompositeString { get; private set; }
    
    public override void _Input(InputEvent @event)
    {
        // IME 입력 처리
    }
}
```

## 데이터 구조

### MapData.cs

```csharp
public class MapData
{
    public int MapId { get; set; }
    public int Width { get; set; }
    public int Height { get; set; }
    public int[,] Tiles { get; set; }
    public List<MapEventData> Events { get; set; }
    public List<NPCSpawnData> NPCs { get; set; }
}
```

### MapEventData.cs

```csharp
public class MapEventData
{
    public Vector2I Position { get; set; }
    public EventType Type { get; set; }
    public int EventId { get; set; }
    public int Flag { get; set; }
}

public enum EventType
{
    On,
    Open,
    Read,
    Search,
    Action,
    Time
}
```

## 리소스 관리

### 리소스 로딩

```csharp
public class ResourceManager
{
    public static Texture2D LoadTexture(string path)
    {
        return GD.Load<Texture2D>(path);
    }
    
    public static MapData LoadMapData(int mapId)
    {
        var path = $"res://Assets/Data/Maps/Map{mapId:D2}.json";
        var json = FileAccess.GetFileAsString(path);
        return JsonSerializer.Deserialize<MapData>(json);
    }
}
```

## 저장/로드 시스템

### SaveManager.cs

```csharp
public class SaveManager
{
    private const string SavePath = "user://save.dat";
    
    public void SaveGame(GameState state)
    {
        var file = FileAccess.Open(SavePath, FileAccess.ModeFlags.Write);
        var json = JsonSerializer.Serialize(state);
        file.StoreString(json);
        file.Close();
    }
    
    public GameState LoadGame()
    {
        if (!FileAccess.FileExists(SavePath))
            return null;
            
        var file = FileAccess.Open(SavePath, FileAccess.ModeFlags.Read);
        var json = file.GetAsText();
        file.Close();
        
        return JsonSerializer.Deserialize<GameState>(json);
    }
}
```

## 프로젝트 설정

### project.godot 주요 설정

```ini
[application]

config/name="AVEJ"
run/main_scene="res://Scenes/Main.tscn"

[rendering]

2d/snap/snap_2d_transforms_to_pixel=true
2d/snap/snap_2d_vertices_to_pixel=true

[input]

# 방향키
ui_up={
"deadzone": 0.5,
"events": [Object(InputEventKey,"resource_local_to_scene":false,"resource_name":"","device":-1,"window_id":0,"alt_pressed":false,"shift_pressed":false,"ctrl_pressed":false,"meta_pressed":false,"pressed":false,"keycode":0,"physical_keycode":4194320,"key_label":0,"unicode":0,"location":0,"echo":false,"script":null)
]
}
```

### Avej.csproj

```xml
<Project Sdk="Godot.NET.Sdk/4.3.0">
  <PropertyGroup>
    <TargetFramework>net6.0</TargetFramework>
    <TargetFramework Condition=" '$(GodotTargetPlatform)' == 'android' ">net7.0</TargetFramework>
    <TargetFramework Condition=" '$(GodotTargetPlatform)' == 'ios' ">net8.0</TargetFramework>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="Scripts/**/*.cs" />
  </ItemGroup>
</Project>
```

## 포팅 전략

### 1단계: 기본 구조 설정
- Godot 프로젝트 생성
- C# 프로젝트 설정
- 기본 씬 구조 생성

### 2단계: 핵심 시스템 포팅
- GameManager
- MapManager
- Player 기본 클래스

### 3단계: 렌더링 시스템
- 타일맵 렌더링
- 스프라이트 렌더링
- UI 렌더링

### 4단계: 게임 로직
- 플레이어 이동
- 이벤트 시스템
- 대화 시스템

### 5단계: 완성도 향상
- 인벤토리
- 저장/로드
- 사운드
- 최적화
