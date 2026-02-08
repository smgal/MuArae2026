//! 대화 상태 (조합형 한글 IME 추가 이전 — 최소 구현)

use bevy::prelude::*;

#[derive(Resource, Default)]
#[allow(dead_code)]
pub struct DialogueState {
    pub npc_entity: Option<Entity>,
    pub input_text: String,
}

impl DialogueState {
    pub fn is_open(&self) -> bool {
        self.npc_entity.is_some()
    }

    pub fn open(&mut self, npc: Entity) {
        self.npc_entity = Some(npc);
        self.input_text.clear();
    }

    pub fn close(&mut self) {
        self.npc_entity = None;
        self.input_text.clear();
    }
}
