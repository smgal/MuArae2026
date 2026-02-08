#![allow(dead_code)]
//! 맵별 대화 응답 (원본 TalkData01, TalkData02, ...)
//! get_talk_response(map_id, personal_id, question) → NPC 응답 문구

/// 원본 KEYWORD_GREETING / KEYWORD_BYE 에 해당하는 문자열 (한글)
pub const KEYWORD_GREETING: &str = "안녕";
pub const KEYWORD_GREETING_ALT: &str = "안녕하세요";
pub const KEYWORD_BYE: &str = "잘가";

/// 맵 ID, NPC personalId(원본 TalkData = MAP_NPC 배열 인덱스 0-based), 질문(키워드)으로 응답 문구 반환.
/// 원본 TalkData(map_id)(personalId, question) 로직을 Rust로 옮긴 것.
/// 인벤토리/MapFlag 미구현 분기는 단순 분기로 처리.
pub fn get_talk_response(map_id: u32, personal_id: u32, question: &str) -> Option<String> {
    match map_id {
        1 => talk_data_01(personal_id, question),
        _ => None,
    }
}

/// map01 (UMapData01) TalkData01
fn talk_data_01(personal_id: u32, question: &str) -> Option<String> {
    let q = question.trim();
    if q.is_empty() {
        return None;
    }

    match personal_id {
        0 => {
            // map01 첫 번째 NPC (name: '') — 대화 없음 또는 기본 응답
            Some("...".into())
        }
        1 => {
            // 도움맨1
            if q == KEYWORD_BYE {
                return Some("그래 다음에 봅세".into());
            }
            if q == KEYWORD_GREETING || q == KEYWORD_GREETING_ALT {
                return Some("어서오게. 여기 처음이지? 나의 이름이 알고싶다면 아래 입력 창에 '이름'이라고 쓰고 enter키를 눌러보게.".into());
            }
            if q == "이름" {
                return Some("자네는 방금 가장 간단한 대화 방식을 깨달은 거라네. 모든 대화는 자네가 건네는 말에 따라 진행되지. 자네가 궁금해한 것은 나의 이름이고, 그 질문에 대한 대답을 하자면 나는 '도움맨1'이지. 알게 모르게 이 세상에는 남에게 도움을 주는 사람들이 많아. 우리같은 '도움맨'처럼.\n\n그리고 대화를 끝내고 싶으면 그냥 enter 키를 누르면 돼. 아니면 그냥 방향키를 이용해서 딴 곳으로 움직여 버려도 마찬가지야.".into());
            }
            if q == "도움맨" {
                return Some("도움맨은 특별한 것은 아니고 이렇게 남에게 도움을 주고는 약간의 수수료를 받는 직업이야.".into());
            }
            if q == "도움맨1" {
                return Some("뭐, 내 이름에 불만이라도 있는겐가?".into());
            }
            if q == "수수료" {
                return Some("그다지 많은 수수료는 아니지만 그나마 먹고 살만은 하지.".into());
            }
            // 모르는 키워드: 랜덤 대사 (고정으로 첫 번째)
            Some("그건 무슨 의미이지? 뜻을 잘 모르겠는데...".into())
        }
        2 => {
            // 도움맨2
            if q == KEYWORD_BYE {
                return Some("그럼 즐거운 게임 되세요.".into());
            }
            if q == KEYWORD_GREETING || q == KEYWORD_GREETING_ALT {
                return Some("안녕하세요. 저의 이름은 도움맨2이고 제가 도움을 드릴 것은 물건을 찾는 방법입니다.\n\n물건을 찾는 방법에는 몇 가지가 있습니다. 가장 쉬운 방법은 'S'(search)키를 눌러서 주위의 물건을 검색할 후 무엇인가가 발견되었을 때 'A'(aquire)키를 눌러서 가지는 것입니다.\n\n그리고 그 다음 방법으로는 'Q'(quickly look around)로 물체를 확인할 후 'A'(accept)를 눌러 검색을 하는 것이 있습니다. 물론 검색 후 그 물건을 가지고 싶을 때는 앞에서 말한 것과 마찬가지로 'A'(aquire)키를 눌러서 가지면 됩니다. 물론 검색을 하려면 물건 바로 옆에 있어야겠죠?\n\n그럼 한 번 시험해 볼까요? 지금 저의 위쪽에 캐비넷을 검색해서 찾은 어떤 물건을 나에게 가져와 보세요.".into());
            }
            Some("저에게 그런걸 물어 보셔도....".into())
        }
        _ => Some("이 메시지가 보이면 가까운 경찰서로 신고해 주세요. 버그입니다.".into()),
    }
}
