//! 대화, 책/메모 열람, 손에 든 물건(장착) 상태 리소스 (시안 4-3 UI 연동)

use bevy::prelude::*;

/// NPC 대화 상태 및 발견 키워드 목록
#[derive(Resource)]
pub struct DialogueState {
    pub npc_id: Option<u32>,
    pub npc_name: String,
    pub input_text: String,
    /// 서사·대화·책에서 발견한 `{키워드}` 목록 (클릭 전송용)
    pub discovered_keywords: Vec<String>,
    /// 이번 프레임에 전송 요청된 키워드 (버튼 클릭 or Enter)
    pub pending_submit: Option<String>,
}

impl Default for DialogueState {
    fn default() -> Self {
        Self {
            npc_id: None,
            npc_name: String::new(),
            input_text: String::new(),
            discovered_keywords: vec![
                "이름".to_string(),
                "열쇠".to_string(),
                "스캔 라인".to_string(),
                "작별".to_string(),
            ],
            pending_submit: None,
        }
    }
}

impl DialogueState {
    pub fn is_open(&self) -> bool {
        self.npc_id.is_some()
    }

    pub fn open(&mut self, npc_id: u32, npc_name: String) {
        self.npc_id = Some(npc_id);
        self.npc_name = if npc_name.is_empty() {
            "이름을 모르는 사람".to_string()
        } else {
            npc_name
        };
        self.input_text.clear();
        self.pending_submit = None;
    }

    pub fn close(&mut self) {
        self.npc_id = None;
        self.npc_name.clear();
        self.input_text.clear();
        self.pending_submit = None;
    }

    /// 새 키워드를 중복 없이 수집 (최대 12개 유지)
    pub fn discover_keyword(&mut self, kw: &str) {
        let trimmed = kw.trim();
        if trimmed.is_empty() || trimmed.starts_with('>') {
            return;
        }
        if !self.discovered_keywords.iter().any(|k| k == trimmed) {
            if self.discovered_keywords.len() >= 12 {
                // 마지막 '작별'은 보존하고 앞쪽 오래된 항목 제거
                self.discovered_keywords.remove(0);
            }
            // '작별' 바로 앞에 삽입
            if let Some(pos) = self.discovered_keywords.iter().position(|k| k == "작별") {
                self.discovered_keywords.insert(pos, trimmed.to_string());
            } else {
                self.discovered_keywords.push(trimmed.to_string());
            }
        }
    }
}

/// 책/메모 열람 상태 (우측 컨텍스트 독 '책 · 메모' 탭)
#[derive(Resource)]
pub struct BookReaderState {
    pub title: String,
    pub pages: Vec<Vec<String>>,
    pub current_page: usize,
}

impl Default for BookReaderState {
    fn default() -> Self {
        Self::orz_diary()
    }
}

impl BookReaderState {
    /// 원작 UResString.pas 오르츠의 일기 발췌본
    pub fn orz_diary() -> Self {
        Self {
            title: "오르츠의 일기".to_string(),
            pages: vec![
                vec![
                    "{> 1일}".to_string(),
                    "나의 이름은 {오르츠}. 나는 한 달 전에 죽었다.".to_string(),
                    "정확하게는 24일 전, 아니 23일 전인지도 모르겠다.".to_string(),
                    "".to_string(),
                    "중요한 것은... 내가 죽어있다는 것을 나 자신이 안다는 것이다.".to_string(),
                    "망각은 빛의 속도로 내 머릿속을 지나간다.".to_string(),
                ],
                vec![
                    "{> 7일}".to_string(),
                    "한동안 우울했다. 어두운 청색 계통의 단색의 세계가".to_string(),
                    "나에게 어떠한 의미를 가지는지 알 수가 없다.".to_string(),
                    "".to_string(),
                    "여기에서는 딱 두 가지가 존재한다.".to_string(),
                    "그것은 {단색의 세계}와 고독이다.".to_string(),
                ],
                vec![
                    "{> 25일}".to_string(),
                    "{코세르}와 헤어진 후 하루를 고민했다.".to_string(),
                    "그가 말한 것 중에서 {스캔 라인}을 넘어선 자에 대한".to_string(),
                    "이야기가 가장 끌렸다.".to_string(),
                    "".to_string(),
                    "그를 만나게 되면 이 부조화스런 세계의 진실을 알 수 있을 것 같다.".to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    pub fn next_page(&mut self) -> bool {
        if self.current_page + 1 < self.pages.len() {
            self.current_page += 1;
            true
        } else {
            false
        }
    }

    pub fn prev_page(&mut self) -> bool {
        if self.current_page > 0 {
            self.current_page -= 1;
            true
        } else {
            false
        }
    }

    pub fn page_count(&self) -> usize {
        self.pages.len().max(1)
    }

    pub fn current_lines(&self) -> &[String] {
        self.pages
            .get(self.current_page)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}

/// 현재 손에 든 물건(장착 아이템) 인덱스 상태
/// `None`이면 맨손, `Some(i)`면 `Inventory.items[i]`를 손에 든 상태
#[derive(Resource, Default)]
pub struct EquippedItem {
    pub index: Option<usize>,
}

impl EquippedItem {
    pub fn clamp_to(&mut self, len: usize) {
        if len == 0 {
            self.index = None;
        } else if let Some(idx) = self.index {
            if idx >= len {
                self.index = Some(len - 1);
            }
        }
    }

    /// `[Z]` 다음 아이템 순환 (맨손 포함: None -> 0 -> 1 -> ... -> len-1 -> None)
    pub fn cycle_next(&mut self, len: usize) {
        if len == 0 {
            self.index = None;
            return;
        }
        self.index = match self.index {
            None => Some(0),
            Some(i) if i + 1 < len => Some(i + 1),
            Some(_) => None,
        };
    }

    /// `[Shift+Z]` 이전 아이템 순환
    pub fn cycle_prev(&mut self, len: usize) {
        if len == 0 {
            self.index = None;
            return;
        }
        self.index = match self.index {
            None => Some(len - 1),
            Some(0) => None,
            Some(i) => Some(i - 1),
        };
    }
}
