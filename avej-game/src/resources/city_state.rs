//! 본편 도시 캠페인(백야항 / 제9도심구) 전역 상태 리소스
//! 4개 구역(빈민·일반 거주·상업·정부) + 10층 선우 백탑 + 지하 구역 진행 상태를 관리한다.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 본편 도시 캠페인 3종 엔딩
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CityEnding {
    /// Ending A: 제3인장 해방 — 백야와 몽상의 합일
    Awakening,
    /// Ending B: 감찰국 법령 집행 — 쌍둥이 지능 영구 봉인
    AuditSeal,
    /// Ending C: 심층 회선 절단 — 도시와 스스로의 해방
    Severed,
}

impl CityEnding {
    pub fn title(self) -> &'static str {
        match self {
            CityEnding::Awakening => "ENDING A — 백야의 깨어남 (합일)",
            CityEnding::AuditSeal => "ENDING B — 감찰국의 봉인 (질서)",
            CityEnding::Severed => "ENDING C — 끊어진 주사선 (자유)",
        }
    }
}

/// 본편 도시 캠페인 상태 리소스
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CityState {
    /// 보유 크레딧 (Cr)
    pub credits: u32,
    /// 도시 시각 (분 단위, 시작 21:40 = 1300.0)
    pub city_minutes: f32,
    /// 신경 안정도 (%) — 상단 10칸 게이지에 표시
    pub neural_sync: f32,
    /// 현재 탐험 중인 구역명 (상태 바/저장 프리뷰용)
    pub current_district: String,
    /// 선우 백탑 승강기 최대 접근 가능 층 (1..=10)
    pub max_spire_floor: u32,
    /// 이동 걸음 누적 (시각 미세 진행용)
    pub step_counter: u32,
    /// 도달한 엔딩
    pub ending: Option<CityEnding>,
    /// 재시작 요청
    #[serde(skip)]
    pub pending_restart: bool,
}

impl Default for CityState {
    fn default() -> Self {
        Self {
            credits: 180,
            city_minutes: 21.0 * 60.0 + 40.0, // 21:40 야간 백야항
            neural_sync: 100.0,
            current_district: "빈민 거주 구역".to_string(),
            max_spire_floor: 3,
            step_counter: 0,
            ending: None,
            pending_restart: false,
        }
    }
}

impl CityState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn formatted_clock(&self) -> String {
        let total = (self.city_minutes.floor() as u32) % (24 * 60);
        format!("{:02}:{:02}", total / 60, total % 60)
    }

    pub fn advance_time(&mut self, mins: f32) {
        self.city_minutes = (self.city_minutes + mins) % (24.0 * 60.0);
    }

    pub fn on_player_step(&mut self) {
        self.step_counter += 1;
        if self.step_counter.is_multiple_of(12) {
            self.advance_time(1.0);
            if self.neural_sync < 100.0 {
                self.neural_sync = (self.neural_sync + 1.0).min(100.0);
            }
        }
    }

    pub fn unlock_spire_floor(&mut self, floor: u32) {
        if floor > self.max_spire_floor {
            self.max_spire_floor = floor.min(10);
        }
    }
}
