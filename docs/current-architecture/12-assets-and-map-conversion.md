# 12. 에셋과 맵 데이터 변환

## 1. 개요

현재 프로젝트에는 두 종류의 데이터 경로가 공존한다.

- **현재 게임이 실제 사용하는 경로**: Rust 맵 모듈에 포함된 WideString 모양 문자열 → `MapData` → 타일 렌더링
- **준비되어 있지만 연결되지 않은 경로**: Pascal 맵 → Python 변환 → JSON → 동기 `std::fs` 로더 → 맵 전환 렌더링

이미지 역시 실제 활성 경로와 보관·시험 경로가 나뉜다.

- **활성**: `tiles1bit.bmp`, Noto Sans KR TTF
- **미등록 또는 미사용**: `object.bmp`, `han1bit.bmp`, 두 JPEG, 원본 이미지 전체 표시 시험 코드

```mermaid
flowchart TB
    subgraph Active[Current active path]
        RustMap[Rust MAP_DATA strings] --> Common[load_map_data_common or local parser]
        Common --> MapData[MapData resource]
        TileBmp[tiles1bit.bmp embedded] --> BmpDecode[BMP decoder]
        BmpDecode --> TileSheet[TileSheet resource]
        MapData --> Renderer[Map renderer]
        TileSheet --> Renderer
    end

    subgraph Dormant[Present but not connected]
        Pascal[Pascal map files] --> Python[convert_map.py]
        Python --> JSON[map JSON]
        JSON --> JsonLoader[map_loader load_map]
        JsonLoader --> Transition[map_transition_system]
        ObjectBmp[object.bmp] --> ObjectLoader[load_object_sheet]
    end
```

## 2. 관련 파일과 역할

| 파일 | 역할 | 현재 연결 |
|---|---|---|
| `assets/sprites/tiles/tiles1bit.bmp` | 타일·캐릭터가 함께 들어 있는 1비트 아틀라스 | 활성 |
| `assets/sprites/tiles/object.bmp` | 컬러 키를 지원하는 24비트 이미지 | 로더는 있으나 미등록 |
| `assets/sprites/tiles/han1bit.bmp` | 원본 한글 비트맵 폰트 | 미사용 |
| `assets/sprites/tiles/JumpRevolution*.jpg` | 참고 이미지 | 코드 참조 없음 |
| `assets/fonts/NotoSansKR-Regular.ttf` | Bevy UI와 콘솔 한글 폰트 | AssetServer 경로 활성 |
| `src/utils/bmp_loader.rs` | 1비트·24비트 BMP를 RGBA로 직접 디코딩 | 활성 |
| `src/systems/tile_sheet_loader.rs` | `tiles1bit.bmp`를 내장하고 `TileSheet` 생성 | Startup 활성 |
| `src/resources/tile_sheet.rs` | 타일 ID → 픽셀 `Rect` 매핑 | 활성 |
| `src/systems/object_sheet_loader.rs` | `object.bmp` 디코딩과 `ObjectSheet` 생성 | 미등록 |
| `src/systems/original_image_display.rs` | 전체 타일 BMP 표시 시험 코드 | 미등록 |
| `assets/maps/map01.pas`~`map06.pas` | 원본 Pascal 맵 데이터 | 변환 입력·참고 자료 |
| `assets/maps/map_COSBEL01.pas` | 원본 추가 맵 데이터 | 변환 입력·참고 자료 |
| `assets/maps/UTileMap.pas` | 원본 문자→타일 및 맵 descriptor 로직 | 포팅 근거 |
| `src/maps/map01.rs`~`map03.rs` | 현재 Rust 맵 문자열·이벤트·NPC·스크립트 | Map01만 Startup 활성 |
| `src/maps/mod.rs` | 공용 WideString 문자 매핑과 `MapData` 조립 | 활성 |
| `scripts/convert_map.py` | Pascal ASCII 맵·이벤트·NPC → JSON | 수동 도구 |
| `tools/convert_map.py` | ASCII 한 줄 → WideString 기호 및 Rust 배열 포맷 | 수동 도구 |
| `tools/convert_all_maps.py` | map01~03 Pascal을 WideString Rust 텍스트로 일괄 변환 | 수동 도구 |
| `assets/maps/map02.json` | 현재 저장소의 유일한 JSON 산출물 | 런타임 비활성, 내용 주의 |
| `src/systems/map_loader.rs` | JSON 동기 로딩·검증 | 함수는 있으나 활성 호출 없음 |
| `src/systems/map_transition.rs` | JSON 맵 로딩 후 타일·NPC 재스폰 | 시스템 미등록 |

## 3. 이미지 에셋 현황

저장소의 실제 파일 형식과 현재 코드 사용 여부는 다음과 같다.

| 에셋 | 실제 형식·크기 | 현재 소비자 | 상태 |
|---|---|---|---|
| `tiles1bit.bmp` | Windows BMP, 256×256, 1 bit | `load_tile_sheet` | 활성 |
| `object.bmp` | Windows BMP, 28×32, 24 bit | `load_object_sheet` | 미등록 |
| `han1bit.bmp` | Windows BMP, 512×256, 1 bit | 없음 | 미사용 |
| `JumpRevolution.jpg` | JPEG, 384×475 | 없음 | 미사용 |
| `JumpRevolution2.jpg` | JPEG, 400×565 | 없음 | 미사용 |
| `NotoSansKR-Regular.ttf` | TrueType font | UI layout, console | 활성 |

`assets/sprites/tiles/README.md`에는 `object.bmp`가 자동으로 플레이어와 NPC에 쓰인다고 적혀 있지만, 현재 `GamePlugin`은 `load_object_sheet`를 등록하지 않으며 캐릭터 시스템은 `TileSheet` 즉 `tiles1bit.bmp`를 사용한다. 이 문서는 소스 연결 상태를 기준으로 한다.

## 4. BMP 디코더

### 4.1 지원 범위

`decode_bmp_to_rgba`는 Windows `BITMAPFILEHEADER` 14바이트와 `BITMAPINFOHEADER` 40바이트를 직접 읽는다.

| 입력 | 변환 |
|---|---|
| 1 bit | 비트 1 → 흰색 RGBA, 비트 0 → 검정 RGBA |
| 24 bit | BGR 세 바이트 → RGBA |
| 24 bit + color key | 키와 같은 BGR 값 → RGBA 0,0,0,0 |
| 그 밖의 bit depth | 오류 |

행 stride는 BMP의 4바이트 정렬 규칙으로 계산한다. 일반적인 bottom-up BMP 행을 읽어 top-row-first RGBA 버퍼로 뒤집는다.

```mermaid
flowchart TD
    Bytes[BMP bytes] --> FH[Read 14 byte file header]
    FH --> Magic{BM signature}
    Magic -- no --> Error[Return error]
    Magic -- yes --> IH[Read 40 byte info header]
    IH --> Seek[Seek to pixel offset]
    Seek --> Depth{Bit count}
    Depth -->|1| Mono[Unpack bits to black or white RGBA]
    Depth -->|24| Color[Read BGR and apply optional color key]
    Depth -->|other| Error
    Mono --> Flip[Reverse bottom-up row order]
    Color --> Flip
    Flip --> Decoded[BmpDecoded width height rgba]
```

### 4.2 현재 제약

- 1비트 BMP의 실제 팔레트 테이블을 읽지 않고 0=검정, 1=흰색으로 고정한다.
- `bi_compression` 값을 검사하거나 압축 BMP를 해제하지 않는다.
- `bi_height`의 부호를 크기 계산에는 반영하지만, top-down BMP 여부에 따라 행 뒤집기를 달리하지 않는다.
- 8비트, 16비트, 32비트 BMP를 지원하지 않는다.
- 헤더 구조가 최소 40바이트인 Windows BMP를 전제로 한다.

현재 저장소의 1비트·24비트 비압축 BMP에는 맞는 제한이지만, 교체 에셋을 추가할 때 이 전제를 확인해야 한다.

## 5. 활성 타일 시트 로딩 경로

`load_tile_sheet`는 파일 시스템 경로 문자열을 로그에 남기지만 실제 바이트는 다음 컴파일 타임 포함으로 가져온다.

```text
include_bytes!("../../assets/sprites/tiles/tiles1bit.bmp")
```

따라서 native와 WASM 모두 실행 중 현재 작업 디렉터리에 의존하지 않고, BMP 변경 시 바이너리를 다시 빌드해야 한다.

```mermaid
sequenceDiagram
    participant Build as Rust compiler
    participant BMP as tiles1bit.bmp
    participant Loader as load_tile_sheet
    participant Decoder as bmp_loader
    participant Assets as Assets Image
    participant World as Bevy World

    BMP->>Build: include_bytes at compile time
    Build->>Loader: embedded byte slice
    Loader->>Decoder: decode with no color key
    Decoder-->>Loader: 256 by 256 RGBA
    Loader->>Assets: add nearest sampled Image
    Assets-->>Loader: Handle Image
    Loader->>World: insert TileSheet
```

Bevy 전역 설정도 `ImagePlugin::default_nearest()`를 사용하고, 생성한 `Image`에도 `ImageSampler::nearest()`를 명시한다. 픽셀 아트가 14×16에서 28×32로 2배 확대될 때 보간으로 흐려지지 않는다.

## 6. `TileSheet` 데이터 모델

```mermaid
classDiagram
    class TileSheet {
        Handle Image image
        u32 tile_width
        u32 tile_height
        u32 tiles_per_row
        get_tile_rect(tile_id, image_size)
    }
    class Image {
        256 by 256 RGBA
        nearest sampler
    }
    class Sprite {
        Handle Image image
        Rect rect
        Vec2 custom_size
    }
    TileSheet --> Image
    TileSheet --> Sprite : computes rect for
```

현재 값은 BMP 셀 14×16, 행당 18개다. `256 / 14`의 정수 몫이 18이므로 행 오른쪽의 남는 픽셀은 타일 셀에 포함되지 않는다. 캐릭터도 이 시트의 5번째 이후 행에서 영역을 선택한다.

## 7. `object.bmp` 경로

`load_object_sheet`는 다음 로직을 이미 구현한다.

1. `object.bmp`를 `include_bytes!`로 포함한다.
2. 24비트 BMP를 RGBA로 디코딩한다.
3. 원본 `$0000FF`를 현재 디코더의 BGR 정수 표현 `0x00FF0000`으로 바꾸어 color key로 넘긴다.
4. nearest `Image`를 만들고 `ObjectSheet { image }`를 리소스로 삽입한다.

```mermaid
flowchart LR
    Object[object.bmp 28 by 32 24 bit] --> Include[include_bytes]
    Include --> Key[Decode with red color key]
    Key --> RGBA[RGBA with transparent key pixels]
    RGBA --> Image[Nearest Bevy Image]
    Image --> Resource[ObjectSheet resource]
    Resource -. no registered consumer .-> Unused[Not rendered]
```

그러나 `GamePlugin` Startup에 `load_object_sheet`가 없고 `ObjectSheet`를 읽는 플레이어·NPC 시스템도 없다. 따라서 현재 실행에서는 디코딩 자체가 일어나지 않는다. 또한 소스 주석은 BMP 셀을 14×16으로 예상하지만 저장소의 실제 파일은 28×32다. 이 경로를 활성화하려면 먼저 한 장 이미지인지 시트인지, 원본에서 어떤 오브젝트에 쓰였는지를 확정해야 한다.

## 8. 그 밖의 이미지·폰트

### 8.1 한글

원본 `han1bit.bmp`는 현재 로더가 없다. UI는 `AssetServer.load("fonts/NotoSansKR-Regular.ttf")`로 TTF를 읽는다. 이 파일은 `include_bytes!`가 아니라 Bevy asset 경로이므로 배포 산출물의 `assets/fonts`에 포함되어야 한다.

### 8.2 원본 이미지 표시 시험

`original_image_display.rs`는 `tiles1bit.bmp` 전체를 RGBA `Image`로 만든 뒤 카메라 자식 스프라이트로 화면 왼쪽 위에 배치하는 시험 시스템을 제공한다. `setup_original_image_test`와 `spawn_original_image_when_loaded` 모두 `GamePlugin`에 등록되지 않아 현재 실행되지 않는다.

### 8.3 JPEG

두 `JumpRevolution` JPEG 파일은 현재 Rust 코드에서 이름이나 경로를 참조하지 않는다.

## 9. 현재 맵 데이터의 실제 경로

초기 실행은 JSON 파일을 읽지 않는다. 실제 흐름은 다음과 같다.

```mermaid
sequenceDiagram
    participant Startup as setup_initial_map_exclusive
    participant Script as Map01Script
    participant Common as load_map_data_common
    participant Map as MapData
    participant Render as setup_map_system

    Startup->>Map: insert MapData default
    Startup->>Script: create and call on_load
    Script->>Common: MAP_DATA MAP_EVENTS MAP_NPCS
    Common->>Common: WideString char to tile ID
    Common->>Map: set tiles events npcs width height
    Startup->>Startup: store CurrentMapScript Map01
    Render->>Map: read populated data
    Render->>Render: spawn tile player NPC entities
```

`maps/map01.rs`는 공용 `load_map_data_common`을 사용한다. `map02.rs`, `map03.rs`는 비슷한 파싱과 문자 매핑을 파일 내부에 다시 구현한다. 현재 `setup_initial_map_exclusive`는 항상 Map01만 생성한다.

### 9.1 WideString 문자 변환

`maps/mod.rs::char_to_tile_id`는 시각적 Unicode 기호를 타일 ID로 바꾼다.

| 종류 | 예시 문자 | 타일 ID 예 |
|---|---|---:|
| 바닥 | 전각 공백, `▣`, `⊙` | 0, 1, 2 |
| 벽 | `▦`, `▩`, `▤` | 18, 19, 20 |
| 문 | `Ｎ`, `＃`, `＊`, `８` | 42, 36, 38, 39 |
| 오브젝트 | `♧`, `◆`, `◇`, `〓` | 54, 57, 65, 64 |
| 계단 | `↖`, `↗`, `↙`, `↘` | 14~17 |
| 알 수 없는 문자 | 기타 | 0 |

행 너비는 Unicode scalar 개수인 `row.chars().count()`의 최대값으로 정하고, 짧은 행은 ID 0으로 패딩한다.

### 9.2 현재 `MapData.map_id`

공용 로더와 Map02/03의 로컬 `on_load`는 `tiles`, `events`, `npcs`, `width`, `height`만 갱신하고 `map_id`를 설정하지 않는다. Startup에서는 `MapData::default()`에서 시작하므로 현재 코드 맵 경로의 Map01 `map_id`는 기본값 0으로 남는다.

## 10. Pascal → WideString → Rust 경로

`tools` 디렉터리는 원본 ASCII 맵을 현재 Rust 상수 형태로 옮기는 보조 경로다.

```mermaid
flowchart LR
    Pascal[assets maps map01 to map03 pas] --> Extract[extract MAP_DATA strings]
    Extract --> ASCII[ASCII rows]
    ASCII --> Table[ASCII_TO_WIDESTRING]
    Table --> Wide[Unicode symbol rows]
    Wide --> Format[format Rust string array]
    Format --> Output[tools output map widestring txt]
    Output --> Manual[Manual copy or review]
    Manual --> Rust[src maps mapNN rs]
```

### 10.1 `tools/convert_map.py`

- `UTileMap.pas`의 문자표를 바탕으로 ASCII 문자 하나를 Unicode 기호 하나로 바꾼다.
- 알려지지 않은 문자는 경고 후 원문을 유지한다.
- Rust 문자열 배열 문법으로 포맷할 수 있다.
- 단독 실행 시 실제 파일을 변환하지 않고 작은 예제를 출력한다.

### 10.2 `tools/convert_all_maps.py`

- map01, map02, map03의 Pascal `MAP_DATA_NN` 배열을 정규식으로 추출한다.
- 위 변환기를 호출한다.
- `tools/output_mapNN_widestring.txt`를 쓴다.
- `src/maps/*.rs`를 자동 수정하지 않는다.
- 이벤트, NPC, 대화·이벤트 함수는 변환하지 않는다.

따라서 이 도구의 산출물은 완전한 런타임 맵이 아니라 타일 문자열을 Rust로 옮기기 위한 중간 자료다.

## 11. Pascal → JSON 경로

`scripts/convert_map.py`는 별도의 파이프라인이다.

```mermaid
flowchart TD
    Input[mapNN.pas or map_COSBEL01.pas] --> Read[Read UTF-8 Pascal text]
    Read --> MapRegex[Extract MAP_DATA array]
    MapRegex --> CharMap[ASCII char_to_tile]
    CharMap --> Tiles[Rectangular tile matrix]
    Read --> EventRegex[Extract MAP_EVENT records]
    EventRegex --> Events[JSON events]
    Read --> NpcRegex[Extract MAP_NPC records]
    NpcRegex --> NPCs[JSON npcs]
    Tiles --> Json[MapData-shaped JSON]
    Events --> Json
    NPCs --> Json
    Json --> File[assets maps mapNN json]
```

명령 형태는 스크립트 디렉터리 기준으로 다음과 같다.

```text
python3 scripts/convert_map.py 1
```

맵 ID 7은 `map_COSBEL01.pas`, 그 외에는 `mapNN.pas`를 입력으로 선택한다. JSON에는 `map_id`, `width`, `height`, `tiles`, `events`, `npcs`를 쓴다.

### 11.1 변환기 제약

- `MAP_DATA_NN`의 ASCII `string` 배열만 찾는다. `MAP_DATA_NNW` 같은 WideString 전용 배열과 맵별 `Char2MapProc` 변형을 완전히 반영하지 않는다.
- 문자표가 `maps/mod.rs::char_to_tile_id`와 별도로 중복되어 있어 두 매핑이 독립적으로 변할 수 있다.
- Pascal 정규식 파싱이므로 주석, 줄바꿈, 타입 표기 변화에 민감하다.
- 이벤트와 NPC는 정해진 record 표기 패턴만 처리한다.
- 대화 함수, 이벤트 함수, 초기화 함수, 맵별 특수 규칙은 JSON으로 변환하지 않는다.

## 12. JSON 로더와 검증

`systems/map_loader.rs::load_map(map_id)`는 `assets/maps/mapNN.json`을 `std::fs::read_to_string`으로 동기 읽고 `serde_json`으로 `MapData`를 역직렬화한다.

```mermaid
flowchart LR
    Id[map_id] --> Path[assets maps mapNN json]
    Path --> FS[std fs read_to_string]
    FS --> Serde[serde_json to MapData]
    Serde --> Validate[validate_map_data]
    Validate --> Rows[height and row widths]
    Validate --> Positions[event and NPC bounds]
    Rows --> Result[MapData result]
    Positions --> Result
```

검증 항목은 다음과 같다.

- `height == tiles.len()`
- 모든 행의 길이가 `width`와 같음
- 모든 이벤트 위치가 맵 범위 안
- 모든 NPC 위치가 맵 범위 안

타일 ID가 시트 범위나 정의된 ID 집합 안에 있는지, 이벤트 ID에 대응하는 스크립트가 있는지, `map_id`가 파일명과 일치하는지는 검증하지 않는다.

## 13. JSON 런타임 연결 상태

`load_map`을 실제로 호출하는 코드는 `map_transition_system`뿐이다. 하지만 `GamePlugin`은 현재 `map_transition_system`을 어느 스케줄에도 등록하지 않는다. `load_map_system`도 비어 있고 미등록이다.

```mermaid
flowchart LR
    Script[Map script] --> Schedule[MapTransition schedule]
    Schedule -. resource receives request .-> Pending[Pending target map]
    Pending -. system not registered .-> NoRun[No JSON load occurs]
    Json[mapNN.json] -. would be read by .-> Transition[map_transition_system]
    Transition -. not in GamePlugin .-> NoRun
```

따라서 Map01 스크립트가 `MapTransition::schedule(2, ...)`을 호출해도 현재 구조에서는 JSON 로드와 재렌더링으로 이어지지 않는다.

### 13.1 현재 `map02.json` 상태

저장소에는 JSON 파일이 `assets/maps/map02.json` 하나만 있다. 현재 내용의 요약은 다음과 같다.

| 필드 | 현재 값 |
|---|---:|
| 파일명상 맵 | 2 |
| `map_id` | 1 |
| `width` × `height` | 63 × 25 |
| 이벤트 수 | 23 |
| NPC 수 | 3 |

이는 현재 `src/maps/map02.rs`의 10×10 Map02 데이터와 일치하지 않고 Map01 형태에 가깝다. JSON 경로를 활성화하기 전에 재생성 또는 출처 확인이 필요하다. 또한 map01, map03 이상의 JSON은 존재하지 않는다.

### 13.2 배포 관점

활성 타일 BMP는 `include_bytes!`이므로 WASM에 포함되지만, JSON 로더는 `std::fs`와 상대 경로를 사용한다. 브라우저 배포에서 이 경로를 그대로 활성화할 수 있다고 가정하면 안 된다. 웹용으로는 Bevy `AssetServer`, HTTP fetch, 또는 컴파일 타임 포함 중 하나로 로딩 계약을 정해야 한다.

## 14. 현재 데이터 소스 우선순위

| 데이터 | 현재 실제 source of truth | 대체·참고 소스 | 상태 |
|---|---|---|---|
| 초기 Map01 타일 | `src/maps/map01.rs::MAP_DATA` | `assets/maps/map01.pas` | Rust 활성 |
| 초기 Map01 이벤트·NPC | `src/maps/map01.rs` 상수 | Pascal records | Rust 활성 |
| Map02/03 코드 데이터 | `src/maps/map02.rs`, `map03.rs` | Pascal | 스크립트는 있으나 전환 미완성 |
| JSON 맵 | `assets/maps/map02.json` | Python 재생성 가능 | 런타임 비활성 |
| 타일·캐릭터 픽셀 | `tiles1bit.bmp` | 원본 리소스 | 활성 |
| 캐릭터 애니메이션 표 | `components/npc.rs` | 원본 `UPlayer.pas` | 활성 |
| 오브젝트 24비트 이미지 | `object.bmp` | 원본 리소스 | 미등록 |
| 한글 글리프 | Noto Sans KR TTF | `han1bit.bmp` | TTF 활성 |

## 15. 새 맵을 추가하는 현재 방식

현재 활성 구조를 유지한다면 필요한 작업은 다음과 같다.

1. `src/maps/mapNN.rs`에 `MAP_DATA`, 이벤트, NPC 상수를 만든다.
2. 필요한 경우 `tools/convert_map.py`로 ASCII를 WideString 기호로 바꾼다.
3. 공용 `load_map_data_common`을 사용하거나 맵별 문자 매핑이 필요하면 차이를 명시한다.
4. `MapScript`의 `on_load`, `on_event`, `on_talk`을 구현한다.
5. `maps/mod.rs`에 모듈을 노출하고 맵 ID → script factory 경로를 만든다.
6. `MapData.map_id`를 명시적으로 설정한다.
7. 맵 전환 시 기존 `MapEntity` 제거, 새 데이터 로드, 타일/NPC 재스폰, 플레이어 위치 검증을 한 흐름으로 연결한다.

JSON을 source of truth로 전환한다면 타일 데이터만 JSON에서 읽고, 맵별 행동 스크립트와 어떻게 결합할지 별도 계약이 필요하다.

```mermaid
flowchart TD
    Choice{Choose map source of truth}
    Choice -->|Rust embedded| Rust[MAP_DATA and MapScript]
    Choice -->|JSON asset| Json[Validated JSON MapData]
    Rust --> Factory[Map ID to MapScript factory]
    Json --> Factory
    Factory --> Load[on_unload and load data and on_load]
    Load --> Spawn[Render tiles and spawn NPC]
    Spawn --> Place[Validate and place player]
```

## 16. 변환·에셋 검증 체크리스트

### 이미지

- BMP signature, bit depth, compression, 실제 크기를 확인한다.
- 1비트 시트가 검정/흰색 팔레트 전제를 따르는지 확인한다.
- 타일 셀 14×16과 화면 크기 28×32가 맞는지 확인한다.
- 가장 큰 사용 타일 ID의 `Rect`가 256×256 안에 드는지 확인한다.
- nearest sampling과 색조 적용 후 스크린샷을 비교한다.
- 새 에셋 로더를 만들었으면 `GamePlugin` 등록과 실제 소비 시스템을 함께 확인한다.

### 맵

- Unicode 문자 수로 계산한 모든 행 너비를 확인한다.
- 모르는 문자가 조용히 바닥 ID 0으로 바뀌지 않았는지 확인한다.
- 이벤트와 NPC 좌표가 범위 안인지 검증한다.
- `map_id`가 모듈·파일명·전환 대상과 일치하는지 확인한다.
- 플레이어 스폰 좌표가 이동 가능한 타일인지 확인한다.
- Pascal 맵별 `Char2MapProc`가 공용 문자표와 다른지 확인한다.
- 변환 결과의 타일 분포, 이벤트 수, NPC 수를 원본과 비교한다.
- native와 WASM에서 같은 로딩 경로가 실제로 동작하는지 각각 검증한다.

## 17. 정리

현재 게임 화면에 연결된 데이터 흐름은 “컴파일된 Rust 맵 문자열 + 컴파일된 1비트 BMP”다. JSON 맵, 24비트 `object.bmp`, 원본 한글 BMP는 향후 경로로 남아 있다. 구조를 단순화하려면 다음 두 결정을 먼저 내려야 한다.

1. 맵 타일 데이터의 source of truth를 Rust 상수와 JSON 중 하나로 정한다.
2. 캐릭터 픽셀의 source of truth를 `tiles1bit.bmp`와 `object.bmp` 중 실제 원본 동작에 맞게 정한다.

그 뒤 변환기, 로더, `GamePlugin` 등록, 맵 전환, 배포 방식을 같은 선택에 맞춰 정리해야 파일 존재와 런타임 동작이 일치한다.
