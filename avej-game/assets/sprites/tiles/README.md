# 원본 게임 타일 이미지

AVEJ 원본 게임에서 사용한 이미지를 여기에 두면 Bevy 포트에서 **원본 이미지 출력 테스트**로 화면에 표시됩니다.

## 원본 파일명 (Delphi/리소스 문서 기준)

- **tiles1bit.bmp** – 타일 시트 (1비트 비트맵)
- **object.bmp** – 오브젝트/캐릭터 스프라이트 (24비트 BMP, 컬러 키 $0000FF 사용)
- **han1bit.bmp** – 한글 폰트 비트맵 (현재는 Noto Sans KR 사용)

## 사용 방법 (BMP 직접 로드)

원본 Delphi 소스(USmD3D9Ex)의 BMP 읽기 로직을 Rust로 포팅해, **BMP 파일을 버퍼로 디코딩한 뒤 Bevy Image로 넣어** 표시합니다.

### 필수 파일

1. **`tiles1bit.bmp`** – 타일맵 렌더링에 사용
   - 이 폴더(`assets/sprites/tiles/`)에 넣습니다.
   - 게임 실행 시 자동으로 로드되어 타일맵에 사용됩니다.

2. **`object.bmp`** – 플레이어 및 NPC 스프라이트에 사용
   - 이 폴더(`assets/sprites/tiles/`)에 넣습니다.
   - 게임 실행 시 자동으로 로드되어 플레이어 스프라이트에 사용됩니다.
   - 컬러 키 $0000FF (빨간색)가 투명도로 처리됩니다.

지원: **1비트 BMP**, **24비트 BMP**. 구현: `src/utils/bmp_loader.rs`.
