# 한글 폰트

대화 UI 및 한글 텍스트 렌더링에 사용할 폰트를 이 폴더에 넣어 주세요.

## 권장 폰트

- **Noto Sans KR** (권장)  
  - [Google Fonts](https://fonts.google.com/noto/specimen/Noto+Sans+KR)에서 다운로드  
  - 사용할 파일: `NotoSansKR-Regular.ttf` → 이 폴더에 `NotoSansKR-Regular.ttf` 이름으로 저장

- **나눔고딕**  
  - [네이버 나눔폰트](https://hangeul.naver.com/2017/nanum)에서 다운로드  
  - 사용할 파일: `NanumGothic.ttf` → 이 폴더에 저장 후, 코드에서 경로를 `fonts/NanumGothic.ttf`로 지정

## 파일 위치

프로젝트에서는 다음 경로를 사용합니다.

- `assets/fonts/NotoSansKR-Regular.ttf`

Noto Sans KR을 쓰지 않을 경우, `src/ui/dialogue.rs`의 폰트 경로를 사용 중인 파일명에 맞게 수정하면 됩니다.
