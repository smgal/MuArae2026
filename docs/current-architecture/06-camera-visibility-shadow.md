# 06. 카메라, 시야, 그림자

## 1. 개요

현재 화면의 “시선 처리”는 서로 다른 네 계층으로 구성된다.

1. `MainCamera`가 플레이어의 월드 위치를 즉시 추적한다.
2. `process_map_visibility_system`이 플레이어 주변의 고정 15×15 창에서 원작식 8방향 flood-fill을 수행하고 **맵 타일만** 숨기거나 보인다.
3. `npc_line_of_sight_system`이 NPC마다 중심·양측 세 지점까지 Bresenham ray를 보내 실제 차폐 여부와 밝기 단계를 계산한다.
4. `shadow_casting_system`이 현재 `ProcessMap` 안에서 보이는 비투과 타일 뒤로 검은 사각뿔 메시를 투영한다.

이 계층들은 같은 `MapData`와 플레이어 위치를 참고하지만 하나의 통합 조명 엔진은 아니다. `ProcessMap`은 타일 범위 마스크, Bresenham ray는 NPC 가시성과 단계 밝기, 그림자 시스템은 별도 검은 `Mesh2d`, 카메라는 월드 투영을 담당한다.

```mermaid
flowchart LR
    Player[Player position] --> Follow[Camera follow]
    Player --> ProcessMap[ProcessMap tile mask]
    Player --> NpcLos[NPC three-ray LOS]
    Player --> Shadow[Shadow projection]
    Map[MapData tile properties] --> ProcessMap
    Map --> NpcLos
    Map --> Casters[ShadowCaster assignment]
    Casters --> Shadow
    ProcessMap --> CasterVisibility[Tile and caster Visibility]
    CasterVisibility --> Shadow
    NpcLos --> NpcDisplay[NPC Visibility and brightness]
    Follow --> View[Main camera view]
    Shadow --> Mesh[Black Mesh2d]
    ProcessMap --> View
    NpcDisplay --> View
    Mesh --> View
```

## 2. 관련 파일과 역할

| 파일 | 주요 타입·함수 | 역할 | 런타임 연결 |
|---|---|---|---|
| `src/systems/map_renderer.rs` | `setup_map_system`, `render_map_tiles` | 메인 카메라 생성, 타일별 `ShadowCaster` 초기 부착 | Startup 활성 |
| `src/components/mod.rs` | `MainCamera` | 월드 렌더링 카메라를 UI 카메라와 구분하는 마커 | 활성 |
| `src/systems/camera.rs` | `camera_follow_player_system` | 메인 카메라 X/Y를 플레이어 X/Y에 복사 | Update 활성 |
| `src/ui/layout.rs` | `MapViewMarker`, `setup_ui_layout_system` | 맵 영역 UI 노드와 별도 UI 카메라 생성 | Startup 활성 |
| `src/ui/camera.rs` | `update_camera_viewport` | UI 노드의 실제 물리 픽셀 영역을 메인 카메라 viewport로 설정 | PostUpdate 활성 |
| `src/systems/visibility.rs` | `process_map_visibility_system`, `npc_line_of_sight_system` | 15×15 타일 마스크와 NPC Bresenham 3-ray를 계산하고 각각 타일/NPC `Visibility` 갱신 | Update 체인 활성 |
| `src/components/npc.rs` | `NpcLineOfSight` | 세 ray 중 도달한 개수 0~3 보관 | 활성 |
| `src/systems/npc_sprite.rs` | `update_npc_sprite_system` | NPC 애니메이션 rect와 LOS 단계별 색 밝기 반영 | Update 체인 활성 |
| `src/core/tiles.rs` | `is_transmittable_tile`, `casts_shadow` | 시야 투과와 그림자 캐스터의 단일 타일 규칙 | 활성 |
| `src/systems/shadow.rs` | `ShadowCaster`, `Shadow`, `shadow_casting_system` | 보이는 캐스터만 투영하고 기존 그림자 엔티티·메시 재사용 | Update 체인 활성 |
| `src/resources/map_data.rs` | `refresh_tile_sprite_at` | 동적 타일 변경 시 캐스터 추가·제거 | 호출 경로 활성 |
| `src/systems/focus_highlight.rs` | `focus_highlight_system` | 시야와 별도로 현재 상호작용 타일 테두리 표시 | Update 활성 |

## 3. 두 카메라 구조

### 3.1 메인 월드 카메라

`setup_map_system`이 다음 구성으로 월드 카메라를 한 대 만든다.

- `Camera2d`
- `MainCamera`
- 초기 위치: 맵 전체 픽셀 크기의 중앙
- 초기 Z: 1000
- 기본 camera order: 0

Startup이 끝난 뒤 `camera_follow_player_system`이 매 Update 플레이어 `Transform.translation.x/y`를 카메라에 그대로 복사한다. 보간, dead zone, 맵 가장자리 clamp는 없다.

### 3.2 UI 카메라

`setup_ui_layout_system`은 다음 구성으로 UI 전용 카메라를 별도로 만든다.

- `Camera2d`
- `Camera { order: 1, clear_color: None }`
- `IsDefaultUiCamera`
- Z=5000

Z=5000은 기본 frustum의 far 범위 밖에 월드 스프라이트를 두기 위한 현재의 우회 방식이다. 이 카메라는 UI를 메인 월드 카메라보다 높은 order로 그린다.

```mermaid
flowchart TB
    Window[Primary Window]
    Main[MainCamera order 0 at z 1000]
    UI[UI Camera order 1 at z 5000]
    World[World sprites near z 0 to 1]
    Nodes[Bevy UI nodes]
    MapRect[Map viewport rectangle]

    World --> Main
    Main --> MapRect
    MapRect --> Window
    Nodes --> UI
    UI --> Window
```

## 4. UI 레이아웃과 메인 카메라 Viewport

레이아웃의 큰 비율은 다음과 같다.

```mermaid
flowchart LR
    Root[Root 100 percent] --> Left[Left column 50 percent]
    Root --> Right[Right column 50 percent]
    Left --> ActionLog[Action log 20 percent]
    Left --> MapView[Map view 60 percent]
    Left --> Status[Status 20 percent]
    Right --> Console[Console 80 percent]
    Right --> Input[Buttons 20 percent]
```

초기 800×600 창이라면 명목상 맵 영역은 왼쪽 절반의 가운데 60%, 즉 대략 400×360이다. 실제 viewport 값은 고정 상수가 아니라 Bevy가 계산한 `ComputedNode`와 `UiGlobalTransform`에서 얻는다.

### 4.1 Viewport 계산

`update_camera_viewport`는 `PostUpdate`에서 동작한다.

```mermaid
sequenceDiagram
    participant Layout as Bevy UI layout
    participant Node as MapViewMarker node
    participant System as update_camera_viewport
    participant Camera as MainCamera
    participant Window as Render target

    Layout->>Node: ComputedNode size and UiGlobalTransform
    System->>Window: physical width and height
    System->>Node: read center and size in physical pixels
    System->>System: center to top-left conversion
    System->>System: clamp x y width height to target
    System->>Camera: set Camera.viewport if changed
```

계산식은 다음과 같다.

```text
left = node_center_x - node_width / 2
top  = node_center_y - node_height / 2
```

이후 위치와 크기를 물리 렌더 타겟 안으로 clamp한다. `ComputedNode::size()`와 `UiGlobalTransform.translation`이 이미 물리 픽셀 단위이므로 창 scale factor를 다시 곱하지 않는다. 이중 스케일링은 viewport가 렌더 타겟을 넘어 wgpu 오류를 만들 수 있기 때문이다.

### 4.2 Viewport가 하지 않는 일

- 카메라 projection의 월드 단위 배율을 별도로 조정하지 않는다.
- 맵 크기에 따라 확대·축소하지 않는다.
- 플레이어가 맵 가장자리에 있을 때 빈 바깥 영역을 막지 않는다.
- UI 노드를 월드 카메라의 자식으로 만들지 않는다.

## 5. 카메라 추적

```mermaid
flowchart LR
    PlayerTransform[Player Transform] --> ReadXY[Read translation x y]
    ReadXY --> MainTransform[MainCamera Transform x y]
    MainTransform --> Viewport[Existing physical viewport]
```

카메라 추적은 `Transform` 변경 감지를 사용하지 않고 매 Update 쿼리한다. 플레이어가 없으면 아무 것도 하지 않는다. 여러 플레이어가 있다면 `iter().next()`의 첫 엔티티만 추적하며, 여러 `MainCamera`가 있다면 모두 같은 플레이어 위치로 이동한다.

## 6. 타일 투과성 규칙

`core::tiles::is_transmittable_tile`은 `ProcessMap` 전파와 NPC Bresenham LOS가 공유하는 중심 판정이다. `casts_shadow(tile_id)`은 이 값의 정확한 반대인 `!is_transmittable_tile(tile_id)`로 정의되어 초기 렌더와 동적 타일 갱신이 같은 기준을 사용한다.

| 타일 그룹 | 대표 ID | 이동 가능 | 시야 통과 |
|---|---:|---:|---:|
| 바닥 | 0~13 | 예 | 예 |
| 계단 | 14~17 | 예 | 예 |
| 벽 | 18~35 | 아니오 | 아니오 |
| 창문형 닫힌 문 | 36 | 아니오 | 예 |
| 열린 문 | 37, 39, 41, 43 | 예 | 예 |
| 일반 닫힌 문 | 38, 40, 42 | 아니오 | 아니오 |
| 창문 | 44 | 아니오 | 예 |
| 일반 오브젝트 | 54~75 | 아니오 | 예 |
| 이동 오브젝트 | 144~148 | 아니오 | 예 |
| 그 밖의 정의되지 않은 ID | 기타 | 대체로 아니오 | 아니오 |

“이동 가능”과 “시야 통과”는 같은 개념이 아니다. 예를 들어 창문과 가구는 통과해 걸을 수 없지만 현재 시야는 통과한다.

## 7. 타일 표시 영역: `ProcessMap`

### 7.1 입력과 고정 로컬 창

`process_map_visibility_system`은 플레이어의 `TilePosition`과 `MapData`를 읽는다. 계산 범위는 유클리드 반경이 아니라 플레이어를 기준으로 한 고정 15×15 직사각형이다.

| 축 | 최소 오프셋 | 최대 오프셋 | 칸 수 |
|---|---:|---:|---:|
| X | -7 | +7 | 15 |
| Y | -6 | +8 | 15 |
| 전체 | - | - | 225 |

맵 가장자리에서는 이 창과 실제 `MapData` 범위의 교집합만 사용한다. 방문 상태는 `[bool; 225]` 고정 배열인 `ProcessMapMask`에 저장한다.

원작 Pascal의 배열 범위는 X `-6..+7`인 14열이었다. 현재 맵 viewport 폭은 400px이고 타일 폭은 28px이므로, 플레이어 중심 기준 왼쪽 화면 경계에는 오프셋 `-7` 타일이 일부 걸린다. 그 열이 `Hidden`으로 남아 검게 보이지 않도록 왼쪽에 한 열을 추가했다. 전파와 차단 규칙은 원작 그대로이며, 범위만 X `-7..+7`로 보정했다.

```mermaid
flowchart TB
    PlayerTile["Player tile"] --> Origin["Window origin: x - 7, y - 6"]
    Origin --> Mask["ProcessMapMask: 15 by 15"]
    Mask --> XRange["X range: player - 7 through player + 7"]
    Mask --> YRange["Y range: player - 6 through player + 8"]
    MapBounds["MapData bounds"] --> Clip["Clip candidates to map"]
    XRange --> Clip
    YRange --> Clip
```

### 7.2 8방향 flood-fill

시작 타일을 표시하고 스택에 넣은 뒤 다음 규칙을 반복한다.

```mermaid
flowchart TD
    Start["Insert and push player tile"] --> Pop["Pop one tile"]
    Pop --> Tile["Read tile ID"]
    Tile --> Pass{"is_transmittable_tile"}
    Pass -->|No| Stop["Keep blocker visible; stop branch"]
    Pass -->|Yes| Eight["Try eight neighboring tiles"]
    Eight --> Window{"Inside local window and map"}
    Window -->|No| Pop
    Window -->|Yes| First{"First insertion into fixed mask"}
    First -->|No| Pop
    First -->|Yes| Push["Push neighbor"]
    Push --> Pop
    Pop -->|Stack empty| Apply["Apply tile Visibility"]
```

- 상하좌우와 대각선을 합친 8방향으로 전파한다.
- 비투과 타일도 표시 마스크에는 들어가지만 그 타일에서 더 확장하지 않는다.
- 단독 벽 뒤에 창 안의 우회 경로가 있으면 반대편에 도달할 수 있다.
- 직교 방향 두 벽 사이의 대각선 연결도 허용한다.
- 위 두 동작은 광학적 LOS가 아니라 원작 `ProcessMap`의 연결 규칙을 보존한 것이다.
- 로컬 창 밖으로 나갔다가 다시 들어오는 우회는 불가능하다.

### 7.3 적용 대상과 변경 감지

출력 쿼리는 `(With<MapEntity>, Without<Npc>)`와 `TilePosition`을 요구한다. 현재 구성에서 타일 스프라이트만 마스크 영향을 받는다.

| 엔티티 종류 | `ProcessMap` 영향 | 별도 처리 |
|---|---:|---|
| 맵 타일 Sprite | 예 | 마스크 안 `Inherited`, 밖 `Hidden` |
| NPC Sprite | 아니오 | Bresenham 3-ray LOS |
| 플레이어 Sprite | 아니오 | 항상 별도 캐릭터 Entity |
| 그림자 Mesh | 직접 영향 없음 | 대응 캐스터 타일의 가시성을 따라 숨김/표시 |
| 포커스 하이라이트 | 아니오 | 포커스 시스템이 독립 관리 |
| UI | 아니오 | UI 카메라가 독립 렌더링 |

플레이어 `TilePosition`과 `MapData`가 모두 변경되지 않았으면 시스템은 즉시 반환한다. 이동·충돌 코드는 타일 좌표가 실제로 달라질 때만 `TilePosition`을 쓰고, 이 시스템 역시 기존 값과 다를 때만 타일 `Visibility`를 쓴다. 따라서 플레이어가 같은 타일 안에서 픽셀 단위로 움직일 때 `ProcessMap`을 다시 만들지 않는다.

계산 자체는 최대 225칸으로 제한되지만 결과 적용은 현재 맵 타일 쿼리 전체를 순회한다. 큰 맵으로 확장할 때는 이 적용 단계가 맵 크기에 비례한다.

## 8. NPC 실제 시선: Bresenham 3-ray

### 8.1 좌표 변환과 ray 종점

NPC 시선은 `ProcessMap`과 독립적으로 `Transform`을 사용한다. 플레이어와 NPC의 Bevy 월드 좌표를 반올림한 뒤, 맵 왼쪽 위 기준 픽셀 좌표로 Y를 다시 뒤집는다.

```text
map_pixel_x = round(world_x)
map_pixel_y = round(map_height * 32 - world_y)
```

각 NPC에 대해 중심과 시선 방향에 수직인 양측 지점을 만든다. 양측 오프셋은 타일 반너비·반높이의 90%를 적용해 NPC 실루엣의 서로 다른 부분을 표본화한다.

```mermaid
flowchart LR
    Player["Player map pixel"] --> Direction["Direction to NPC center"]
    Center["NPC center"] --> Direction
    Direction --> Perp["Normalized perpendicular"]
    Perp --> Left["NPC left-side target"]
    Perp --> Right["NPC right-side target"]
    Center --> Rays["Three targets"]
    Left --> Rays
    Right --> Rays
```

### 8.2 `IsMyEyesReached` 판정

세 종점마다 픽셀 단위 Bresenham 선분을 걷는다. 같은 타일 안의 연속 픽셀은 다시 조회하지 않고, 새 타일에 들어갈 때만 `MapData`와 `is_transmittable_tile`을 검사한다.

```mermaid
flowchart TD
    RayStart["Start Bresenham ray"] --> Sample["Visit current pixel"]
    Sample --> NewTile{"Entered a new tile"}
    NewTile -->|No| End{"Reached target"}
    NewTile -->|Yes| Bounds{"Inside map"}
    Bounds -->|No| Blocked["Ray blocked"]
    Bounds -->|Yes| Transparent{"Tile transmittable"}
    Transparent -->|No| Blocked
    Transparent -->|Yes| End
    End -->|No| Step["Advance one Bresenham pixel"]
    Step --> Sample
    End -->|Yes| Reached["Ray reached"]
```

이 방식에서는 단독 벽을 다른 경로로 우회하지 않는다. 선분이 지나는 타일 하나라도 비투과이면 해당 ray는 실패한다. 창문과 창문형 닫힌 문처럼 `is_transmittable_tile`이 참인 타일은 통과한다.

### 8.3 가시성과 밝기

도달한 ray 수는 `NpcLineOfSight.rays_reached`에 0~3으로 저장된다. 0개이면 NPC `Visibility`를 `Hidden`으로, 하나 이상이면 `Inherited`로 설정한다. 바로 다음 체인 단계인 `update_npc_sprite_system`이 원작의 8비트 정수 연산을 그대로 적용한다.

먼저 `lighten = ray_count × 255 div 3`을 구한다. 3개보다 적으면 `lighten += lighten >> 7`로 보정한 뒤, 각 8비트 RGB 채널 `C`를 `(C × lighten) >> 8`로 바꾼다. 3개이면 양자화 없이 원래 `ScreenColorMask`를 그대로 사용한다.

| 도달 ray 수 | Entity Visibility | 8비트 RGB 출력 | 화면 의미 |
|---:|---|---:|---|
| 0 | `Hidden` | 0 | 보이지 않음 |
| 1 | `Inherited` | `floor(C × 85 / 256)` | 약 1/3 밝기 |
| 2 | `Inherited` | `floor(C × 171 / 256)` | 약 2/3 밝기 |
| 3 | `Inherited` | `C` | 전체 테마 밝기 |

```mermaid
flowchart LR
    Count["Count three ray results"] --> Zero{"Reached count"}
    Zero -->|0| Hidden["Hidden; RGB factor 0"]
    Zero -->|1| OneRay["Inherited; floor C times 85 over 256"]
    Zero -->|2| TwoRays["Inherited; floor C times 171 over 256"]
    Zero -->|3| Full["Inherited; full RGB"]
```

`MapData`나 플레이어 `Transform`이 바뀌면 모든 NPC를 다시 검사한다. 둘 다 그대로라면 `Transform`이 변경된 NPC만 검사한다. 이동 후보가 충돌로 완전히 막히면 `player_input_system`은 플레이어 `Transform`을 다시 쓰지 않으므로 벽을 미는 입력만으로 LOS가 재실행되지는 않는다. `Visibility`와 `rays_reached`는 계산 결과가 기존 값과 다를 때만 쓴다.

NPC는 `ProcessMap` 창으로 제한되지 않으며 최대 시선 거리도 없다. 따라서 카메라에 실제로 잡히는지는 별개지만, 맵의 먼 NPC도 벽이 없으면 LOS 결과상 보일 수 있다.

## 9. 그림자 캐스터 생성

초기 `render_map_tiles`와 `MapData::refresh_tile_sprite_at`은 모두 `casts_shadow(tile_id)`가 참인 타일에 `ShadowCaster`를 붙인다.

```text
ShadowCaster {
    shadow_entity: None
}
```

캐스터 위치와 크기는 타일 Entity의 이미 Y 반전된 `Transform`과 공용 `TILE_WIDTH/TILE_HEIGHT`에서 계산한다. `shadow_entity`는 이 캐스터에 대응하는 독립 메시 Entity를 기억한다.

```mermaid
classDiagram
    class CasterTile {
        Sprite
        Transform
        TilePosition
        Visibility
        ShadowCaster
    }
    class ShadowCaster {
        Option~Entity~ shadow_entity
    }
    class ShadowEntity {
        Mesh2d
        MeshMaterial2d
        Visibility
        Shadow
        MapEntity
    }
    CasterTile *-- ShadowCaster
    ShadowCaster --> ShadowEntity : stores entity id
```

그림자 Entity는 캐스터의 자식이 아니다. 메시 정점 자체가 절대 월드 좌표이기 때문이다.

## 10. 그림자 메시 계산

### 10.1 캐스터 사각형

캐스터 중심과 타일 크기 28×32로 네 경계를 구한다.

```text
bx_min = caster_x - 14
bx_max = caster_x + 14
by_min = caster_y - 16
by_max = caster_y + 16
```

플레이어가 캐스터의 왼쪽·가운데·오른쪽, 아래·가운데·위 중 어디에 있는지를 3×3 상태로 분류한다. 플레이어가 캐스터 사각형 내부인 중앙 상태면 유효한 실루엣이 없다고 판단한다.

### 10.2 투영

상태에 따라 실루엣의 두 모서리 `v0`, `v3`를 선택한다. 두 모서리를 플레이어 반대 방향으로 1500배 연장하여 `v1`, `v2`를 만들고, 여섯 정점의 두 삼각형으로 변환한다.

```text
v1 = player + (v0 - player) * 1500
v2 = player + (v3 - player) * 1500
triangles = [v0, v1, v2, v0, v2, v3]
```

```mermaid
flowchart LR
    Player["Player world point"] --> Sector["Classify relative sector"]
    Box["Caster tile bounds"] --> Sector
    Sector --> Edge["Choose silhouette corners v0 and v3"]
    Player --> Extend["Extend away by factor 1500"]
    Edge --> Extend
    Extend --> Far["Far vertices v1 and v2"]
    Edge --> Triangles["Two triangles, six vertices"]
    Far --> Triangles
    Triangles --> Mesh["Mesh2d at z 0.1"]
```

머티리얼은 모든 그림자가 공유하는 불투명 검정 `ColorMaterial`이다. 시스템의 `Local<Option<Handle<ColorMaterial>>>`에 최초 한 번만 만든다.

## 11. 그림자 갱신과 메시 재사용

`shadow_casting_system`은 다음 입력 중 하나라도 변경된 경우에만 본 계산을 수행한다.

- 플레이어 `Transform`
- `MapData`
- 어느 캐스터 타일의 `Transform` 또는 `Visibility`

전역 입력인 플레이어와 맵이 그대로일 때만 캐스터별 변경 여부를 먼저 검사하며, 관련 입력이 모두 그대로면 즉시 반환한다. 실행할 때 캐스터 쿼리 전체를 순회하지만 `Hidden` 캐스터는 형상을 계산하지 않고, 이미 만든 그림자 Entity가 있으면 그것도 `Hidden`으로 바꿔 보관한다.

```mermaid
sequenceDiagram
    participant Mask as ProcessMap
    participant System as shadow_casting_system
    participant Caster as ShadowCaster tile
    participant Mesh as Existing Mesh asset
    participant Shadow as Shadow entity

    Mask->>Caster: update tile Visibility if different
    System->>System: check player, map, caster transform and visibility
    alt no relevant change
        System-->>System: return
    else relevant change
        loop every caster
            System->>Caster: read Visibility
            alt caster hidden
                System->>Shadow: hide existing entity
            else caster visible
                System->>System: calculate six vertices
                alt existing mesh available
                    System->>Mesh: replace position attribute in place
                    System->>Shadow: show existing entity
                else first visible frame
                    System->>Shadow: create entity and mesh once
                end
            end
        end
    end
```

정상적인 기존 그림자는 같은 `Mesh2d` 핸들과 Entity를 유지하면서 `Assets<Mesh>` 안의 position attribute만 갱신한다. 캐스터가 숨거나 유효한 실루엣이 없을 때도 despawn하지 않고 숨겨 재사용한다. 보관 중인 Mesh asset이 외부에서 제거된 예외 상황에서만 새 handle을 만들어 복구한다.

플레이어 이동 중에도 기존 Mesh asset의 정점만 바뀌며 새 asset이 프레임마다 추가되지는 않는다. 실제 위치가 픽셀 단위로 바뀌는 동안에는 시스템이 실행되어 모든 캐스터를 순회하고, 그중 보이는 캐스터의 정점을 계속 갱신한다. 이동이 벽에 완전히 막힌 프레임에는 `Transform`을 다시 쓰지 않으므로 다른 입력이 없다면 이 변경 경로는 발화하지 않는다.

## 12. 시야와 그림자의 합성 순서

```mermaid
flowchart BT
    Floor["Floor z 0.0"] --> Object["Objects z 0.05"]
    Object --> Shadow["Opaque black shadow z 0.1"]
    Shadow --> Wall["Walls and doors z 0.2"]
    Wall --> NPC["NPC z 0.5"]
    NPC --> Player["Player and focus z 1.0"]
```

- `ProcessMap` 밖의 맵 타일은 `Hidden`이다.
- 캐스터 타일이 `Hidden`이면 대응 그림자도 숨으므로 로컬 창 밖 그림자를 투영하지 않는다.
- 그림자는 바닥과 낮은 오브젝트보다 위, 벽·문·NPC·플레이어보다 아래에 그려진다.
- NPC는 그림자보다 높은 Z=0.5에 있고, 별도 Bresenham 결과로 숨김과 밝기가 결정된다.
- 검정 머티리얼은 반투명이 아니라 불투명이다.

```mermaid
flowchart LR
    ProcessMap["15 by 15 ProcessMap"] --> TileVisibility["Map tile Visibility"]
    TileVisibility --> VisibleCaster["Visible ShadowCaster filter"]
    VisibleCaster --> ShadowMesh["Reusable shadow meshes"]
    ThreeRay["NPC Bresenham three-ray"] --> NpcVisibility["NPC Visibility"]
    ThreeRay --> NpcBrightness["NPC tier brightness"]
```

따라서 타일 마스크, NPC LOS, 벽의 투영 그림자는 서로 입력을 공유하면서도 목적이 분리되어 있다. `ProcessMap`의 우회 가능 flood-fill 결과를 NPC LOS로 해석하면 안 된다.

## 13. 동적 타일 변경과 캐스터 동기화

초기와 즉시 갱신 경로는 같은 캐스터 판정식을 사용한다.

| 경로 | 캐스터 처리 |
|---|---|
| 초기 `render_map_tiles` | `casts_shadow(tile_id)`이면 `ShadowCaster` 부착 |
| `MapData::refresh_tile_sprite_at` | 같은 `casts_shadow(tile_id)`로 `ShadowCaster` 추가·제거 |
| `update_map_tiles_system` | Sprite만 갱신하며 캐스터 구조는 변경하지 않음 |

```mermaid
flowchart TD
    TileChange["Tile ID changes"] --> Api{"Mutation path"}
    Api -->|set_tile_and_update_sprite| Immediate["Refresh one Sprite"]
    Immediate --> Rule["Apply unified casts_shadow rule"]
    Rule --> Caster["Add or remove ShadowCaster"]
    Api -->|set_tile only| Changed["MapData marked changed"]
    Immediate --> Changed
    Changed --> Broad["update_map_tiles_system"]
    Broad --> SpriteOnly["Refresh tile Sprites only"]
    Changed --> ProcessMap["Recompute ProcessMap and NPC LOS"]
    ProcessMap --> Shadow["Refresh visible shadows"]
```

창문형 닫힌 문 ID 36처럼 투과 가능한 타일은 두 생성 경로 모두 캐스터가 아니며, 일반 닫힌 문처럼 비투과 타일은 두 경로 모두 캐스터다. 남은 제약은 **데이터만 바꾸는 `set_tile` 경로가 ECS의 `ShadowCaster` 구조를 재구성하지 않는다는 점**이다. 차폐성이 바뀌는 타일은 즉시 갱신 helper를 사용해야 한다.

## 14. 스케줄과 순서 보장

```mermaid
flowchart LR
    Fixed["FixedUpdate player_input_system"] --> UpdateChain["Update ordered chain"]
    UpdateChain --> Collision["player_collision_system"]
    Collision --> ProcessMap["process_map_visibility_system"]
    ProcessMap --> NpcLos["npc_line_of_sight_system"]
    NpcLos --> NpcSprite["update_npc_sprite_system"]
    NpcSprite --> Shadow["shadow_casting_system"]
```

| 스케줄 | 시스템 | 명시적 관계 |
|---|---|---|
| Startup | UI 레이아웃 → 초기 맵 → 맵 렌더링 | Startup 전체 체인 안에서 순서 보장 |
| FixedUpdate | `player_input_system` | 60Hz 설정 |
| PreUpdate | `handle_map_triggers_exclusive` | 단독 등록; 맵 변경이 Update보다 먼저 발생 |
| Update | 충돌 → `ProcessMap` → NPC LOS → NPC Sprite → 그림자 | `.chain()`으로 이 다섯 단계 순서 보장 |
| Update | `camera_follow_player_system` | 위 체인과 상대 순서 없음 |
| Update | `update_map_tiles_system` | 위 체인과 상대 순서 없음 |
| PostUpdate | `update_camera_viewport` | UI 레이아웃 결과로 viewport 갱신 |

체인 안에서는 타일 좌표 확정, 캐스터 타일 가시성, NPC LOS, NPC 밝기, 그림자 순서가 같은 프레임에 일관된다. 플레이어 이동은 FixedUpdate이므로 이후 Update가 최신 Transform과 TilePosition을 읽는다. 다만 다른 Update 그룹까지 포함한 전역 SystemSet 계약은 아직 없다.

## 15. 현재 한계와 검증 포인트

### 카메라

- 맵 경계 clamp와 부드러운 추적이 없다.
- viewport는 창 경계에는 clamp하지만 최소 맵 표시 크기나 aspect ratio를 강제하지 않는다.
- UI 카메라의 월드 분리는 render layer가 아니라 Z/far 거리 우회에 의존한다.

### `ProcessMap`

- 타일 마스크는 의도적으로 광학적 LOS가 아닌 8방향 flood-fill이다. 단독 벽 우회와 대각선 모서리 연결을 허용한다.
- 15×15 창은 X축은 대칭이지만 Y축 범위는 `-6..+8`이며, 화면 크기나 viewport에서 동적으로 계산되지 않는다.
- 현재 가시/비가시만 있고 한 번 본 타일을 기억하는 `Explored` 상태는 없다.
- 계산은 225칸으로 제한되지만 결과를 쓸 때 맵 타일 전체를 순회한다.

### NPC LOS

- 최대 거리나 `ProcessMap` 창 제한이 없어 먼 NPC도 세 ray가 통하면 LOS상 표시된다.
- 플레이어가 움직이는 동안 NPC마다 픽셀 Bresenham ray 세 개를 다시 계산하므로 NPC 수와 거리에 따라 비용이 증가한다.
- 중심과 양측의 세 표본만 사용하므로 복잡한 실루엣의 부분 가림을 연속적인 면적으로 계산하지는 않는다.
- 밝기는 0/1/2/3 ray의 네 단계이며 부드러운 시간 보간은 없다.

### 그림자

- 실행 시 캐스터 전체를 순회하며, 숨은 캐스터는 건너뛰지만 보이는 캐스터의 정점은 플레이어 이동마다 갱신한다.
- 한 번 표시된 캐스터의 그림자 Entity와 Mesh asset은 숨은 뒤에도 재사용을 위해 남는다. 자산 수는 프레임마다 늘지 않지만 방문한 캐스터 수까지 증가할 수 있다.
- 1500 배율은 맵·카메라 크기와 무관한 고정 투영 길이다.
- 그림자는 불투명 검정이고 물리 기반 조명이나 반투명 감쇠는 아니다.

### 동적 타일과 통합

- `set_tile`만 호출하면 Sprite 광역 갱신은 되지만 `ShadowCaster` 추가·제거는 되지 않는다.
- 광역 `update_map_tiles_system`과 단일 `refresh_tile_sprite_at`은 모두 `Without<Npc>`로 맵 타일만 선택한다.
- 카메라 추적, 타일 광역 갱신, 포커스는 시야·그림자 체인과 전역 순서 계약이 없다.

## 16. 변경 시 권장 검증 시나리오

1. 800×600, HiDPI, 창 크기 변경 각각에서 viewport가 맵 UI 노드를 넘지 않는지 확인한다.
2. 플레이어가 맵 네 모서리로 갈 때 15×15 마스크가 맵 경계에서 올바르게 잘리는지 확인한다.
3. 단독 벽 우회, L자 모서리 대각선 연결, 로컬 창을 벗어난 우회 차단이 원작 `ProcessMap` 규칙과 같은지 확인한다.
4. 닫힌 벽과 창문형 문을 사이에 두고 NPC 중심·양측 ray가 각각 0/1/2/3개 도달하는 장면의 밝기를 비교한다.
5. NPC가 그림자보다 앞인 Z=0.5에서 단계 밝기로 보이고, 0 ray에서는 완전히 숨는지 확인한다.
6. 문 ID 36~43을 즉시 갱신 helper로 바꿀 때 `casts_shadow`와 `ShadowCaster`가 같은 결과인지 확인한다.
7. 플레이어가 같은 타일 안에서 움직일 때 `ProcessMap`은 재계산하지 않고 NPC ray와 가시 그림자만 갱신되는지 측정한다.
8. 긴 맵과 많은 NPC에서 LOS 시간, 전체 캐스터 순회 시간, `Assets<Mesh>` 개수가 프레임마다 증가하지 않는지 계측한다.
