# 05. 렌더링 파이프라인

## 1. 문서 범위

이 문서는 현재 `avej-game`의 Rust/Bevy 코드가 맵, 타일, 플레이어, NPC, 애니메이션, 포커스 표시를 어떻게 화면에 그리는지 설명한다. 원본 Delphi 설계의 의도보다 **현재 `GamePlugin`에 실제 등록되어 실행되는 경로**를 우선한다.

현재 렌더링의 핵심은 다음과 같다.

- Bevy 0.18의 `Sprite`, `Image`, `Mesh2d`, `Camera2d`를 사용한다.
- `tiles1bit.bmp`를 직접 디코딩하여 하나의 `TileSheet` 리소스로 만든다.
- 바닥·벽·오브젝트 타일뿐 아니라 플레이어와 NPC도 같은 `TileSheet`에서 사각형 영역을 잘라 쓴다.
- 맵 좌표는 왼쪽 위가 원점이고 Y가 아래로 증가하지만, Bevy 월드 좌표는 Y가 위로 증가한다. 모든 배치 시 Y를 뒤집는다.
- 화면 색조는 `ScreenColorMask`를 각 타일·캐릭터 스프라이트의 `Sprite.color`에 곱하는 방식이다.
- 맵 렌더링 카메라와 UI 카메라는 별도 엔티티다. 자세한 내용은 [06-camera-visibility-shadow.md](./06-camera-visibility-shadow.md)를 참고한다.

```mermaid
flowchart LR
    BMP[tiles1bit.bmp] --> Decode[decode_bmp_to_rgba]
    Decode --> Image[Bevy Image]
    Image --> Sheet[TileSheet resource]
    Map[MapData tiles] --> TileRender[render_map_tiles]
    Sheet --> TileRender
    Sheet --> PlayerAnim[update_player_sprite_system]
    Sheet --> NpcAnim[update_npc_sprite_system]
    PlayerPos[Player Transform] --> NpcLos[npc_line_of_sight_system]
    Map --> NpcLos
    NpcLos --> Sight[NpcLineOfSight rays_reached]
    Sight --> NpcAnim
    TileRender --> TileEntities[Tile Sprite entities]
    PlayerAnim --> PlayerEntity[Player Sprite entity]
    NpcAnim --> NpcEntities[NPC Sprite entities]
    Mask[ScreenColorMask] --> TileRender
    Mask --> PlayerAnim
    Mask --> NpcAnim
    TileEntities --> Camera[Main Camera]
    PlayerEntity --> Camera
    NpcEntities --> Camera
```

## 2. 관련 파일과 역할

| 파일 | 주요 타입·함수 | 현재 역할 | 런타임 연결 |
|---|---|---|---|
| `src/main.rs` | `main` | Bevy 기본 플러그인, nearest 이미지 샘플링, `GamePlugin` 등록 | 활성 |
| `src/core/mod.rs` | `GamePlugin` | 렌더링 관련 Startup/Update/PostUpdate 시스템 등록 | 활성 |
| `src/systems/tile_sheet_loader.rs` | `load_tile_sheet` | 내장된 1비트 BMP를 RGBA `Image`와 `TileSheet`로 변환 | Startup 활성 |
| `src/utils/bmp_loader.rs` | `decode_bmp_to_rgba` | 1비트·24비트 BMP 직접 디코딩 | 타일 시트 경로에서 활성 |
| `src/resources/tile_sheet.rs` | `TileSheet`, `get_tile_rect` | 타일 ID를 BMP 픽셀 사각형으로 변환 | 활성 |
| `src/systems/map_renderer.rs` | `setup_map_system`, `render_map_tiles`, `spawn_player`, `spawn_npcs`, `update_map_tiles_system` | 초기 월드 렌더링과 변경된 타일 스프라이트 갱신 | 활성 |
| `src/resources/map_data.rs` | `MapData`, `set_tile_and_update_sprite`, `refresh_tile_sprite_at` | 맵 데이터와 단일 타일의 즉시 렌더링 동기화 | 활성 |
| `src/systems/player_sprite.rs` | `PlayerSpriteAnimation`, `update_player_sprite_system` | 플레이어의 시간 기반 프레임 선택 | Update 활성 |
| `src/systems/visibility.rs` | `process_map_visibility_system`, `npc_line_of_sight_system` | 타일 표시 마스크와 NPC 3-ray LOS를 별도로 계산 | Update 체인 활성 |
| `src/systems/npc_sprite.rs` | `update_npc_sprite_system` | NPC 종류·시간에 따른 프레임과 LOS 단계별 밝기 선택 | Update 체인 활성 |
| `src/components/npc.rs` | `NpcLineOfSight`, `FACE_TABLE`, `ANIME_TABLE` | 도달 ray 수와 캐릭터 종류별 아틀라스/애니메이션 데이터 | 활성 |
| `src/systems/tile_animation.rs` | `TileAnimation`, `tile_animation_system` | 타일 ID 21~26의 반복 애니메이션 | Update 활성 |
| `src/resources/screen_color.rs` | `ScreenColorMask` | 현재 색조와 UI 팔레트 보관 | 활성 |
| `src/core/theme.rs` | `ScreenColor`, `ThemePalette` | green/white/vermilion 색상 정의 | 활성 |
| `src/systems/focus_highlight.rs` | `focus_highlight_system` | 포커스 타일 둘레에 네 개의 선 스프라이트 표시 | Update 활성 |
| `src/systems/object_sheet_loader.rs` | `ObjectSheet`, `load_object_sheet` | `object.bmp`를 디코딩하는 별도 경로 | **미등록** |
| `src/systems/original_image_display.rs` | 테스트 상태와 표시 시스템 | 전체 BMP를 카메라 자식 스프라이트로 표시하는 시험 코드 | **미등록** |

## 3. Startup 렌더링 순서

`GamePlugin`은 다음 Startup 시스템을 `.chain()`으로 연결한다. 따라서 이 다섯 단계의 순서는 명시적으로 보장된다.

```mermaid
sequenceDiagram
    participant App as GamePlugin
    participant TLS as load_tile_sheet
    participant Items as load_item_registry_system
    participant UI as setup_ui_layout_system
    participant Script as setup_initial_map_exclusive
    participant Render as setup_map_system
    participant World as Bevy World

    App->>TLS: Startup 1
    TLS->>World: Image와 TileSheet 삽입
    App->>Items: Startup 2
    Items->>World: ItemRegistry 구성
    App->>UI: Startup 3
    UI->>World: UI 카메라와 레이아웃 생성
    App->>Script: Startup 4
    Script->>World: MapData 생성 후 Map01 데이터 주입
    App->>Render: Startup 5
    Render->>World: MainCamera 생성
    Render->>World: 모든 타일 스폰
    Render->>World: 플레이어와 NPC 스폰
```

`load_tile_sheet`가 디스크 비동기 로딩을 기다리는 구조가 아니라 `include_bytes!`로 포함된 파일을 즉시 디코딩하므로, `setup_map_system`이 실행될 때 `TileSheet`와 대응 `Image`가 이미 존재한다. 디코딩에 실패하면 로더가 리소스를 삽입하지 않고 반환하며, 맵 렌더러는 색상 사각형으로 폴백한다.

## 4. 좌표계와 타일 배치

### 4.1 좌표계

| 좌표계 | 원점 | X 증가 | Y 증가 |
|---|---|---|---|
| `MapData.tiles[y][x]` | 맵 왼쪽 위 | 오른쪽 | 아래 |
| Bevy 2D 월드 | 맵 왼쪽 아래 쪽을 기준으로 계산 | 오른쪽 | 위 |
| UI/Viewport 물리 좌표 | 창 왼쪽 위 | 오른쪽 | 아래 |

타일 크기는 `TILE_WIDTH = 28`, `TILE_HEIGHT = 32`다. 타일 중심의 월드 좌표는 다음과 같다.

```text
world_x = tile_x * 28 + 14
world_y = (map_height - tile_y - 1) * 32 + 16
```

```mermaid
flowchart TB
    MapPos[Map tile x y] --> X[world_x = x times 28 plus 14]
    MapPos --> Flip[flip_y = map_height minus y minus 1]
    Flip --> Y[world_y = flip_y times 32 plus 16]
    X --> Transform[Transform translation]
    Y --> Transform
```

`render_map_tiles`, `spawn_player`, `spawn_npcs`, 포커스 하이라이트, 충돌 시스템의 `tile_to_world`가 같은 변환 규칙을 사용한다. 반대 변환은 `collision::world_to_tile`이 담당한다.

### 4.2 초기 플레이어 위치

`spawn_player`는 맵별 시작점 필드를 읽지 않고 `(width / 2, height / 2)`에 플레이어를 둔다. 플레이어는 `MapEntity`가 아니므로 맵 전환용 일괄 삭제 대상으로 분류되지 않는다.

## 5. 타일 시트와 타일 ID

실제 `tiles1bit.bmp`는 256×256, 1비트 BMP다. 원본 게임의 화면 타일은 28×32이지만 BMP 안의 셀은 그 절반인 14×16이다. 로더는 다음 값을 `TileSheet`에 기록한다.

| 필드 | 현재 값 | 의미 |
|---|---:|---|
| `tile_width` | 14 | BMP 안 셀 너비 |
| `tile_height` | 16 | BMP 안 셀 높이 |
| `tiles_per_row` | `256 / 14 = 18` | 한 행에서 사용하는 셀 수 |
| `Sprite.custom_size` | 28×32 | 월드에 표시하는 크기 |

타일 ID의 픽셀 사각형 계산은 다음과 같다.

```text
row = tile_id / 18
column = tile_id % 18
min = (column * 14, row * 16)
max = min + (14, 16)
```

`TileSheet::get_tile_rect`는 계산한 사각형이 이미지 경계를 넘으면 `None`을 반환한다. 렌더러는 이때 아틀라스 대신 ID 구간별 단색 스프라이트를 만든다.

```mermaid
flowchart TD
    Id[Tile ID] --> Pos[row and column]
    Pos --> Rect[pixel Rect]
    Rect --> Bounds{Inside Image}
    Bounds -- yes --> Atlas[Sprite image plus rect]
    Bounds -- no --> Fallback[Fallback color Sprite]
    Atlas --> Scale[custom_size 28 by 32]
    Fallback --> Scale
```

## 6. 맵 타일 엔티티

`render_map_tiles`는 `MapData`의 모든 `(x, y)`를 순회하고, 유효한 타일마다 독립 엔티티 하나를 만든다.

```mermaid
classDiagram
    class TileEntity {
        Entity id
    }
    class Sprite {
        image
        rect
        custom_size
        color
    }
    class Transform {
        translation x y z
    }
    class TilePosition {
        u32 x
        u32 y
    }
    class MapEntity
    class ShadowCaster {
        Option shadow_entity
    }
    class TileAnimation {
        Vec pattern
        Timer timer
        usize current_idx
    }

    TileEntity *-- Sprite
    TileEntity *-- Transform
    TileEntity *-- TilePosition
    TileEntity *-- MapEntity
    TileEntity o-- ShadowCaster : casts_shadow only
    TileEntity o-- TileAnimation : tile 21 through 26 only
```

### 6.1 Z 배치

초기 맵 렌더러의 현재 Z 값은 다음과 같다.

| 대상 | 조건 | Z |
|---|---|---:|
| 바닥·계단 타일 | `tile_id < 18` | 0.0 |
| 일반 오브젝트 타일 | 54~71 또는 144~148 | 0.05 |
| NPC | 모든 NPC | 0.5 |
| 그림자 메시 | `Shadow` | 0.1 |
| 그 밖의 타일 | 벽·문·기타 | 0.2 |
| 플레이어 | `Player` | 1.0 |
| 포커스 테두리 | `FocusHighlight` | 1.0 |

`spawn_player`의 `Transform`은 Z=1.0이다. 포커스 테두리도 같은 Z를 사용하므로 둘의 겹침 순서를 Z만으로 명확히 구분하지 않는다.

```mermaid
flowchart BT
    Floor[Floor z 0.0] --> Object[Objects z 0.05]
    Object --> Shadow[Shadow z 0.1]
    Shadow --> Wall[Walls and doors z 0.2]
    Wall --> NPC[NPC z 0.5]
    NPC --> Top[Player and focus z 1.0]
```

## 7. 플레이어와 NPC 스프라이트

### 7.1 플레이어 엔티티

`spawn_player`가 만드는 주요 렌더링 관련 컴포넌트는 다음과 같다.

- `Player`
- `TilePosition`
- `Direction`
- `InputDirection`
- `PlayerSpriteAnimation { phase: 0 }`
- 빈 이미지 핸들을 가진 `Sprite { custom_size: 28×32 }`
- 월드 위치와 Z=1.0을 가진 `Transform`

첫 Startup 단계에서는 스프라이트의 실제 이미지와 `rect`가 비어 있다. 이후 Update의 `update_player_sprite_system`이 `TileSheet` 영역을 지정한다.

### 7.2 NPC 엔티티

각 `NPCSpawn`은 다음 렌더링 관련 컴포넌트를 갖는다.

- `Npc { name, char_type }`
- 대화용 `NpcId`
- `NpcTilePosition`
- 포커스·충돌 시스템 등이 공유하는 `TilePosition`
- `NpcSpriteAnimation { phase: npc_index }`
- `NpcLineOfSight { rays_reached: 0 }`
- `Sprite`, `Transform`, `MapEntity`

NPC에 공용 `TilePosition`을 함께 붙인 이유는 포커스와 플레이어 이동 충돌 등이 같은 좌표 타입으로 NPC를 찾기 때문이다. 타일 `ProcessMap` 쿼리는 `Without<Npc>`로 NPC를 제외하며, NPC 표시 여부는 별도 `npc_line_of_sight_system`이 `Transform` 기반으로 결정한다.

```mermaid
classDiagram
    class CharacterSprite
    class Player {
        name
        movement_accumulator
    }
    class Npc {
        name
        char_type
    }
    class TilePosition
    class PlayerSpriteAnimation {
        phase
    }
    class NpcSpriteAnimation {
        phase
    }
    class NpcLineOfSight {
        rays_reached 0 through 3
    }
    class Sprite
    class Transform

    CharacterSprite <|-- Player
    CharacterSprite <|-- Npc
    Player *-- TilePosition
    Player *-- PlayerSpriteAnimation
    Player *-- Sprite
    Player *-- Transform
    Npc *-- TilePosition
    Npc *-- NpcSpriteAnimation
    Npc *-- NpcLineOfSight
    Npc *-- Sprite
    Npc *-- Transform
```

이 다이어그램의 `CharacterSprite`는 설명용 개념이며 실제 Rust 타입은 아니다. 현재 코드는 상속 대신 ECS 컴포넌트 조합을 사용한다.

## 8. 캐릭터 애니메이션

플레이어와 NPC 애니메이션은 모두 0.25초 간격의 시간 틱을 사용한다.

```text
time_tick = floor(elapsed_seconds / 0.25)
sequence_index = (time_tick + phase) % sequence_length
add_pattern = ANIME_TABLE[char_type][sequence_index] - 'A'
```

`FACE_TABLE`은 `char_type` 0~7을 `[0, 3, 6, 9, 13, 18, 22, 26]`으로 매핑한다. 최종 사각형은 다음처럼 계산한다.

```text
sprite_x = ((face % 18) + add_pattern) * 14
sprite_y = (5 + face / 18) * 16
```

```mermaid
flowchart LR
    Clock[Elapsed time] --> Tick[quarter second tick]
    Phase[Entity phase] --> Index[Sequence index]
    Tick --> Index
    Type[char_type] --> Anime[ANIME_TABLE]
    Index --> Anime
    Anime --> Pattern[add_pattern 0 through 3]
    Type --> Face[FACE_TABLE]
    Face --> Rect[Character Rect]
    Pattern --> Rect
    Rect --> Sprite[Update Sprite rect]
```

중요한 현재 동작은 다음과 같다.

- 플레이어는 항상 `char_type = 0`, `face = 0`으로 계산된다.
- `Direction`은 이동과 포커스 방향에 쓰이지만 플레이어 이미지 영역 선택에는 쓰이지 않는다. 이는 현재 코드가 원본 `TPlayer.Display`의 실제 사용식을 따른 결과다.
- NPC는 `char_type`마다 다른 `FACE_TABLE`과 `ANIME_TABLE`을 사용한다.
- NPC의 `phase`가 배열 인덱스이므로 여러 NPC가 완전히 같은 프레임에서 시작하지 않는다.
- NPC는 중심·양측으로 보낸 세 LOS ray 중 도달한 수에 따라 원작의 8비트 정수식을 적용한다. 1개와 2개일 때 각 RGB 채널 `C`는 `floor(C×85/256)`, `floor(C×171/256)`이고, 3개면 원래 `ScreenColorMask`를 그대로 쓴다. 0개이면 Entity도 `Hidden`이다.
- 이미지가 아직 `Assets<Image>`에 없거나 계산된 사각형이 범위를 넘으면 해당 프레임은 갱신하지 않는다.

## 9. 타일 애니메이션

초기 렌더링 시 ID 21~26인 타일에만 `TileAnimation`을 붙인다.

```mermaid
stateDiagram-v2
    [*] --> T21
    T21 --> T22: 0.2 sec
    T22 --> T23: 0.2 sec
    T23 --> T24: 0.2 sec
    T24 --> T25: 0.2 sec
    T25 --> T26: 0.2 sec
    T26 --> T21: 0.2 sec
```

`tile_animation_system`은 `Sprite.rect`만 바꾼다. `MapData` 안의 실제 타일 ID는 바꾸지 않으므로 충돌, 포커스, 시야 판정은 애니메이션의 시작 ID를 계속 사용한다.

## 10. 화면 색조와 폴백 렌더링

`ScreenColorMask`는 `DEFAULT_THEME`에서 초기화된다. 현재 기본값은 `green`이다. 1비트 시트에서 흰 픽셀은 선택한 색조로 보이고 검은 픽셀은 검은색으로 남는다.

```mermaid
flowchart LR
    Config[DEFAULT_THEME] --> Theme[ScreenColor]
    Theme --> Palette[ThemePalette]
    Palette --> Mask[ScreenColorMask.color]
    Texture[Texture pixel] --> Multiply[Sprite color multiplication]
    Mask --> Multiply
    Multiply --> Output[Rendered pixel]
```

폴백은 다음 두 곳에 별도로 구현되어 있다.

- `systems/map_renderer.rs::fallback_color_sprite`
- `resources/map_data.rs::fallback_color_sprite`

두 함수의 ID별 기본 색상 값이 서로 다르다. 따라서 타일 시트가 없을 때 초기 렌더링과 런타임 단일 타일 갱신의 색이 일치하지 않을 수 있다.

## 11. 포커스 하이라이트

`focus_detection_system`이 만든 단일 `FocusTarget`을 `focus_highlight_system`이 읽는다. 대상 타일 안쪽에 폭 2픽셀의 사각형 선 네 개를 각각 `Sprite` 엔티티로 만든다.

| 포커스 타입 | 팔레트 색상 |
|---|---|
| `Look`, `Action`, `Open` | `focus_look` |
| `Search` | `focus_search` |
| `Talk` | `focus_talk` |

하이라이트 엔티티는 `MapEntity`가 아니며 `TilePosition`도 없다. 따라서 맵 타일 전용 `ProcessMap`의 숨김 대상이나 맵 전환용 일괄 삭제 대상에는 포함되지 않는다. 시스템은 매 Update마다 기존 하이라이트 네 개를 제거하고 새 네 개를 만든다.

## 12. 런타임 타일 변경 경로

문 열기처럼 한 타일이 바뀔 때 두 갱신 경로가 공존한다.

```mermaid
flowchart TD
    Event[Map script changes a tile] --> Helper{Which API}
    Helper -->|set_tile_and_update_sprite| Set[MapData.set_tile]
    Set --> Immediate[refresh_tile_sprite_at]
    Immediate --> OneSprite[Replace one Sprite]
    Immediate --> Caster[Add or remove ShadowCaster]
    Set --> Changed[MapData marked changed]
    Helper -->|MapData.set_tile only| Changed
    Changed --> Broad[update_map_tiles_system]
    Broad --> All[Re-evaluate queried MapEntity Sprites]
```

`set_tile_and_update_sprite`는 exclusive `World` 접근을 이용해 해당 위치의 스프라이트를 즉시 교체하고 `ShadowCaster`도 조정한다. 그 뒤 `MapData` 변경 감지로 `update_map_tiles_system`도 실행될 수 있다.

현재 구조에서 주의할 점은 다음과 같다.

1. `update_map_tiles_system`과 `refresh_tile_sprite_at`은 모두 `(With<MapEntity>, Without<Npc>)`로 실제 맵 타일만 선택한다.
2. 광역 갱신은 `Sprite`만 바꾼다. 타일 종류가 바닥에서 벽으로 바뀌어도 `Transform.z`, `TileAnimation`, `ShadowCaster`를 함께 재구성하지 않는다.
3. 초기 렌더러와 즉시 갱신은 모두 `casts_shadow(tile_id) = !is_transmittable_tile(tile_id)`을 사용한다. 다만 `MapData::set_tile`만 호출하면 광역 시스템이 `ShadowCaster`를 추가·제거하지 않으므로, 차폐성이 바뀌는 타일은 `set_tile_and_update_sprite` 경로를 사용해야 한다. 자세한 내용은 [06-camera-visibility-shadow.md](./06-camera-visibility-shadow.md)를 참고한다.

## 13. Update 시스템 연결 상태

```mermaid
flowchart TB
    Fixed[FixedUpdate] --> Move[player_input_system]
    Pre[PreUpdate] --> Trigger[handle_map_triggers_exclusive]
    Update[Update] --> CameraFollow[camera_follow_player_system]
    Update --> TileAnim[tile_animation_system]
    Update --> FocusDetect[focus_detection_system]
    Update --> FocusDraw[focus_highlight_system]
    Update --> TileRefresh[update_map_tiles_system]
    Update --> PlayerAnim[update_player_sprite_system]
    Update --> Ordered[ordered visibility and render chain]
    Ordered --> Collision[player_collision_system]
    Collision --> ProcessMap[process_map_visibility_system]
    ProcessMap --> NpcLos[npc_line_of_sight_system]
    NpcLos --> NPCAnim[update_npc_sprite_system]
    NPCAnim --> Shadow[shadow_casting_system]
    Post[PostUpdate] --> Viewport[update_camera_viewport]
```

Startup 다섯 단계뿐 아니라 `player_collision_system → ProcessMap → NPC LOS → NPC sprite → shadow`도 `.chain()`으로 순서가 보장된다. 이 체인 덕분에 NPC 밝기는 같은 프레임의 LOS 결과를 읽고, 그림자는 같은 프레임에 갱신된 타일 캐스터 `Visibility`를 읽는다. 다만 카메라, 타일 광역 갱신, 포커스, 플레이어 애니메이션 등 다른 Update 등록 그룹과 이 체인의 상대 순서는 명시되지 않았다.

## 14. 현재 연결 여부 요약

| 기능 | 구현 파일 존재 | `GamePlugin` 등록 | 현재 게임 화면에서 사용 |
|---|---:|---:|---:|
| `tiles1bit.bmp` 직접 로드 | 예 | 예 | 예 |
| 맵 타일 스프라이트 | 예 | 예 | 예 |
| 플레이어 스프라이트 애니메이션 | 예 | 예 | 예 |
| NPC 스프라이트 애니메이션 | 예 | 예 | 예 |
| NPC Bresenham 3-ray 가시성·단계 밝기 | 예 | 예 | 예 |
| 타일 15×15 `ProcessMap` 마스크 | 예 | 예 | 예 |
| ID 21~26 타일 애니메이션 | 예 | 예 | 해당 ID가 있을 때 |
| 테마 색조 | 예 | 예 | 예 |
| 포커스 테두리 | 예 | 예 | 포커스가 있을 때 |
| `object.bmp` 로더 | 예 | 아니오 | 아니오 |
| `OriginalImageTestState` 시험 표시 | 예 | 아니오 | 아니오 |
| JSON 기반 맵 전환 렌더링 | 예 | 전환 시스템 미등록 | 아니오 |

## 15. 구조를 변경할 때 지켜야 할 불변식

- 타일 좌표 Y와 월드 좌표 Y의 방향이 반대라는 점을 모든 스폰·이동·포커스·그림자 코드에서 일관되게 유지한다.
- 타일 ID와 `TileSheet` 사각형 매핑은 14×16 BMP 셀, 행당 18개를 기준으로 한다.
- 픽셀 아트에는 nearest 샘플링과 정수 배율 2배를 유지한다.
- 맵 타일을 갱신하는 광역·단일 타일 쿼리 모두 `Without<Npc>` 필터를 유지한다.
- 동적 타일 변경 시 화면 이미지뿐 아니라 Z, 시야 투과성, 그림자 캐스터, 타일 애니메이션 상태까지 같은 타일 ID에서 파생되도록 동기화해야 한다.
- 시야 차단과 그림자 캐스터 여부는 각각 별도 숫자 범위를 만들지 않고 `is_transmittable_tile`과 그 반대인 `casts_shadow`를 단일 기준으로 사용한다.
- 새 렌더링 시스템을 추가할 때 `GamePlugin` 등록 여부와 스케줄 순서를 함께 문서화한다.
