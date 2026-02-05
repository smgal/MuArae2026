# 기술 스택 상세 설계

## 개요

Godot + C# 기반 AVEJ 게임 포팅을 위한 기술 스택을 상세히 설계합니다.

## 핵심 기술 스택

### 게임 엔진
- **Godot 4.3+**: 최신 안정 버전
- **렌더러**: Vulkan (기본), OpenGL (폴백)
- **스크립팅**: C# (.NET 6.0+)

### 프로그래밍 언어
- **C#**: 메인 개발 언어
- **GDScript**: 필요시 간단한 스크립트 (선택)

### 개발 도구
- **IDE**: 
  - Visual Studio 2022 (권장)
  - JetBrains Rider
  - VS Code + C# 확장
- **버전 관리**: Git
- **빌드 시스템**: Godot 내장 빌드 시스템

## 렌더링 시스템

### 타일맵 렌더링

#### Godot TileMap 시스템 활용

```csharp
// TileMap 노드 사용
public partial class MapRenderer : TileMap
{
    private TileSet _tileSet;
    
    public void LoadMap(MapData mapData)
    {
        // 타일셋 설정
        _tileSet = GD.Load<TileSet>("res://Assets/Tilesets/MainTileset.tres");
        TileSet = _tileSet;
        
        // 타일 배치
        for (int y = 0; y < mapData.Height; y++)
        {
            for (int x = 0; x < mapData.Width; x++)
            {
                var tileId = mapData.Tiles[x, y];
                SetCell(0, new Vector2I(x, y), 0, GetTileSourceId(tileId));
            }
        }
    }
}
```

#### 타일셋 설정
- **타일 크기**: 28x32 픽셀 (원본과 동일)
- **오프셋**: 필요시 조정
- **물리 레이어**: 충돌 감지용

### 스프라이트 렌더링

#### 플레이어 스프라이트

```csharp
public partial class Player : CharacterBody2D
{
    private AnimatedSprite2D _sprite;
    
    public override void _Ready()
    {
        _sprite = GetNode<AnimatedSprite2D>("AnimatedSprite2D");
        _sprite.Play("idle_down");
    }
    
    public void SetDirection(FaceDir direction)
    {
        var animation = direction switch
        {
            FaceDir.Down => "walk_down",
            FaceDir.Up => "walk_up",
            FaceDir.Left => "walk_left",
            FaceDir.Right => "walk_right",
            _ => "idle_down"
        };
        _sprite.Play(animation);
    }
}
```

### UI 렌더링

#### 텍스트 영역

```csharp
public partial class TextArea : Control
{
    private RichTextLabel _textLabel;
    private ScrollContainer _scrollContainer;
    
    public void WriteLine(string text, Color color = Colors.White)
    {
        _textLabel.AppendText($"[color={color.ToHtml()}]{text}[/color]\n");
        // 자동 스크롤
        _scrollContainer.ScrollVertical = (int)_scrollContainer.GetVScrollBar().MaxValue;
    }
}
```

#### 한글 폰트

```csharp
// 폰트 리소스 설정
var font = GD.Load<FontFile>("res://Assets/Fonts/Korean/NotoSansKR-Regular.ttf");
_textLabel.AddThemeFontOverride("normal_font", font);
```

## 입력 시스템

### 키보드 입력

#### Godot Input 시스템 활용

```csharp
public override void _Input(InputEvent @event)
{
    if (@event is InputEventKey keyEvent && keyEvent.Pressed)
    {
        HandleKeyInput(keyEvent.Keycode);
    }
}

private void HandleKeyInput(Key keycode)
{
    switch (keycode)
    {
        case Key.Up:
            MovePlayer(Vector2.Up);
            break;
        case Key.Down:
            MovePlayer(Vector2.Down);
            break;
        case Key.Left:
            MovePlayer(Vector2.Left);
            break;
        case Key.Right:
            MovePlayer(Vector2.Right);
            break;
        case Key.Q:
            PerformLookAction();
            break;
        case Key.W:
            PerformTalkAction();
            break;
        case Key.S:
            PerformSearchAction();
            break;
        case Key.A:
            PerformAction();
            break;
    }
}
```

### 한글 입력 (IME)

#### InputEventText 활용

```csharp
public partial class IMEHandler : Node
{
    public string CompleteString { get; private set; } = "";
    public string CompositeString { get; private set; } = "";
    
    public override void _Input(InputEvent @event)
    {
        if (@event is InputEventKey keyEvent)
        {
            if (keyEvent.Pressed && keyEvent.Keycode == Key.Enter)
            {
                OnInputComplete();
            }
            else if (keyEvent.Pressed && keyEvent.Keycode == Key.Escape)
            {
                OnInputCancel();
            }
        }
        else if (@event is InputEventText textEvent)
        {
            // 한글 입력 자동 처리 (Godot이 IME 처리)
            if (textEvent.Unicode > 0)
            {
                CompositeString += char.ConvertFromUtf32(textEvent.Unicode);
                OnTextChanged();
            }
        }
    }
    
    private void OnInputComplete()
    {
        CompleteString += CompositeString;
        CompositeString = "";
        OnTextChanged();
    }
}
```

**특징**:
- Godot이 시스템 IME를 자동으로 처리
- Windows/macOS/Linux 모두 지원
- 추가 구현 불필요

## 리소스 관리

### 리소스 로딩

#### Godot 리소스 시스템 활용

```csharp
public class ResourceManager
{
    // 텍스처 로딩
    public static Texture2D LoadTexture(string path)
    {
        return GD.Load<Texture2D>(path);
    }
    
    // 맵 데이터 로딩
    public static MapData LoadMapData(int mapId)
    {
        var path = $"res://Assets/Data/Maps/Map{mapId:D2}.json";
        var json = FileAccess.GetFileAsString(path);
        return JsonSerializer.Deserialize<MapData>(json);
    }
    
    // 오디오 로딩
    public static AudioStream LoadAudio(string path)
    {
        return GD.Load<AudioStream>(path);
    }
}
```

### 리소스 경로 관리

```csharp
public static class ResourcePaths
{
    public const string Tiles = "res://Assets/Sprites/Tiles/";
    public const string Characters = "res://Assets/Sprites/Characters/";
    public const string Maps = "res://Assets/Data/Maps/";
    public const string Fonts = "res://Assets/Fonts/";
}
```

## 데이터 직렬화

### JSON 직렬화

#### System.Text.Json 활용

```csharp
using System.Text.Json;
using System.Text.Json.Serialization;

public class MapData
{
    [JsonPropertyName("mapId")]
    public int MapId { get; set; }
    
    [JsonPropertyName("width")]
    public int Width { get; set; }
    
    [JsonPropertyName("height")]
    public int Height { get; set; }
    
    [JsonPropertyName("tiles")]
    public int[][] Tiles { get; set; }
    
    public static MapData FromJson(string json)
    {
        return JsonSerializer.Deserialize<MapData>(json);
    }
    
    public string ToJson()
    {
        return JsonSerializer.Serialize(this, new JsonSerializerOptions
        {
            WriteIndented = true
        });
    }
}
```

### 바이너리 직렬화 (선택)

```csharp
// 성능이 중요한 경우 바이너리 포맷 사용
public class BinarySerializer
{
    public static byte[] Serialize(object obj)
    {
        // MessagePack 또는 Protocol Buffers 사용
    }
    
    public static T Deserialize<T>(byte[] data)
    {
        // 역직렬화
    }
}
```

## 물리 시스템

### 충돌 감지

#### Godot Physics 활용

```csharp
public partial class Player : CharacterBody2D
{
    public override void _PhysicsProcess(double delta)
    {
        var direction = GetInputDirection();
        
        if (direction != Vector2.Zero)
        {
            Velocity = direction * Speed;
            MoveAndSlide();
        }
    }
    
    private bool CanMove(Vector2 direction)
    {
        // RayCast로 충돌 체크
        var spaceState = GetWorld2D().DirectSpaceState;
        var query = PhysicsRayQueryParameters2D.Create(
            GlobalPosition,
            GlobalPosition + direction * TileSize
        );
        var result = spaceState.IntersectRay(query);
        return result.Count == 0;
    }
}
```

## 오디오 시스템

### 사운드 재생

```csharp
public class AudioManager : Node
{
    private AudioStreamPlayer _musicPlayer;
    private AudioStreamPlayer _sfxPlayer;
    
    public void PlayMusic(string path)
    {
        var stream = GD.Load<AudioStream>(path);
        _musicPlayer.Stream = stream;
        _musicPlayer.Play();
    }
    
    public void PlaySFX(string path)
    {
        var stream = GD.Load<AudioStream>(path);
        _sfxPlayer.Stream = stream;
        _sfxPlayer.Play();
    }
}
```

## 네트워킹 (향후 확장)

### 멀티플레이어 지원 (선택)

```csharp
// Godot의 MultiplayerAPI 활용
public partial class NetworkManager : Node
{
    public void StartServer(int port)
    {
        var peer = new ENetMultiplayerPeer();
        peer.CreateServer(port);
        Multiplayer.MultiplayerPeer = peer;
    }
    
    public void ConnectToServer(string address, int port)
    {
        var peer = new ENetMultiplayerPeer();
        peer.CreateClient(address, port);
        Multiplayer.MultiplayerPeer = peer;
    }
}
```

## 성능 최적화

### 객체 풀링

```csharp
public class ObjectPool<T> where T : Node, new()
{
    private Queue<T> _pool = new();
    private int _maxSize;
    
    public T Get()
    {
        if (_pool.Count > 0)
        {
            return _pool.Dequeue();
        }
        return new T();
    }
    
    public void Return(T obj)
    {
        if (_pool.Count < _maxSize)
        {
            _pool.Enqueue(obj);
        }
        else
        {
            obj.QueueFree();
        }
    }
}
```

### 배치 렌더링

```csharp
// MultiMesh 활용
public partial class BatchRenderer : Node2D
{
    private MultiMesh _multiMesh;
    
    public void AddSprite(Vector2 position, Texture2D texture)
    {
        // MultiMesh에 추가
    }
    
    public override void _Draw()
    {
        // 배치 렌더링
    }
}
```

## 디버깅 도구

### 디버그 오버레이

```csharp
public partial class DebugOverlay : Control
{
    private Label _fpsLabel;
    private Label _positionLabel;
    
    public override void _Process(double delta)
    {
        _fpsLabel.Text = $"FPS: {Engine.GetFramesPerSecond()}";
        var player = GetNode<Player>("/root/Game/Player");
        _positionLabel.Text = $"Pos: {player.Position}";
    }
}
```

### 프로파일링

```csharp
// Godot의 프로파일러 활용
public void ProfileFunction()
{
    var startTime = Time.GetTicksMsec();
    // 함수 실행
    var endTime = Time.GetTicksMsec();
    GD.Print($"Function took {endTime - startTime}ms");
}
```

## 빌드 및 배포

### 데스크톱 빌드

```bash
# Windows
godot --headless --export-release "Windows Desktop" ./build/avej.exe

# macOS
godot --headless --export-release "macOS" ./build/avej.app

# Linux
godot --headless --export-release "Linux/X11" ./build/avej.x86_64
```

### 모바일 빌드

```bash
# Android
godot --headless --export-release "Android" ./build/avej.apk

# iOS
godot --headless --export-release "iOS" ./build/avej.ipa
```

### 웹 빌드

```bash
# HTML5
godot --headless --export-release "Web" ./build/index.html
```

## 외부 라이브러리

### NuGet 패키지

```xml
<ItemGroup>
  <!-- JSON 직렬화 -->
  <PackageReference Include="System.Text.Json" Version="8.0.0" />
  
  <!-- 로깅 (선택) -->
  <PackageReference Include="Serilog" Version="3.1.1" />
  
  <!-- 단위 테스트 (선택) -->
  <PackageReference Include="NUnit" Version="3.14.0" />
</ItemGroup>
```

## 설정 관리

### 설정 파일

```csharp
public class GameSettings
{
    public int ScreenWidth { get; set; } = 800;
    public int ScreenHeight { get; set; } = 600;
    public bool Fullscreen { get; set; } = false;
    public float MasterVolume { get; set; } = 1.0f;
    
    public static GameSettings Load()
    {
        var path = "user://settings.json";
        if (FileAccess.FileExists(path))
        {
            var json = FileAccess.GetFileAsString(path);
            return JsonSerializer.Deserialize<GameSettings>(json);
        }
        return new GameSettings();
    }
    
    public void Save()
    {
        var path = "user://settings.json";
        var file = FileAccess.Open(path, FileAccess.ModeFlags.Write);
        file.StoreString(JsonSerializer.Serialize(this));
        file.Close();
    }
}
```

## 결론

Godot + C# 기술 스택은 AVEJ 게임 포팅에 매우 적합합니다:

1. **렌더링**: TileMap 시스템으로 타일맵 렌더링 간단
2. **입력**: 시스템 IME 자동 처리로 한글 입력 간단
3. **리소스**: Godot 리소스 시스템으로 관리 용이
4. **크로스 플랫폼**: 한 번 작성으로 모든 플랫폼 지원
5. **성능**: 충분한 성능 제공

이 기술 스택으로 효율적이고 유지보수 가능한 포팅이 가능합니다.
