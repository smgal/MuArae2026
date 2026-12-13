//! 『잔압 04: 숨의 감속』 SF 추리 데모 핵심 상태 리소스
//! - 2막 서사 위상 (Prologue 03:25 생전 에피소드 -> Investigation 03:40 밀실 수사 -> Climax)
//! - 대기압 상승(Rising Equilibrium) 및 폐압 ΔP 잔량
//! - 테드 창 「숨」 기반 주관/외부 시간 왜곡 시계 (대기압 상승 -> 사고 감속 -> 외부 시계 가속)
//! - 5대 핵심 진실 추리 플래그 및 3종 엔딩 상태

use bevy::prelude::*;

/// 서사 진행 위상
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StoryPhase {
    /// 03:25 ~ 03:37: 베른 박사가 살아 있는 야간 순찰 프롤로그 (인물 성격·갈등 복선)
    #[default]
    Prologue,
    /// 03:40~: 에어락 봉쇄 및 베른 정지 사건 발생 후 본격 추리 수사
    Investigation,
}

/// 데모 3종 엔딩
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoEnding {
    /// Ending A (True): 스캔 라인 너머 의식 이주
    Migration,
    /// Ending B: 고요한 평형 수용
    Equilibrium,
    /// Ending C: 03:40 스냅샷 루프
    Loop,
}

impl DemoEnding {
    pub fn title(self) -> &'static str {
        match self {
            DemoEnding::Migration => "ENDING A — 숨의 이주 (True Ending)",
            DemoEnding::Equilibrium => "ENDING B — 고요한 평형",
            DemoEnding::Loop => "ENDING C — 03:40 스냅샷 루프",
        }
    }
}

/// 5대 핵심 추리 진실 체크리스트
#[derive(Debug, Clone, Default)]
pub struct MysteryTruths {
    /// #1 역압 트릭 (베른의 폐는 가득 찼으나 배출구 역압 ΔP=1 bar로 정지)
    pub reverse_pressure: bool,
    /// #2 충전 장부 모순 (마라의 거짓말 + 03:39 카일 기동 기록)
    pub ledger_contradiction: bool,
    /// #3 도란의 무차압 (ΔP = 0 bar + 03:38 수동 에어락 봉쇄 + 텅 빈 대기실)
    pub doran_zero_dp: bool,
    /// #4 단색 아카이브 진실 (베른 일지 4p + 공명기 시뮬레이션 증명)
    pub simulation_proof: bool,
    /// #5 거울 속 04-K (자가 해부경으로 카일 자신이 베른의 포크임을 확인 + 03:25 기억 버퍼)
    pub mirror_04k: bool,
}

impl MysteryTruths {
    pub fn count(&self) -> usize {
        [
            self.reverse_pressure,
            self.ledger_contradiction,
            self.doran_zero_dp,
            self.simulation_proof,
            self.mirror_04k,
        ]
        .into_iter()
        .filter(|&v| v)
        .count()
    }
}

/// SF 추리 데모 상태 리소스
#[derive(Resource, Debug, Clone)]
pub struct MysteryState {
    /// 현재 서사 위상 (Prologue 03:25 -> Investigation 03:40)
    pub phase: StoryPhase,
    /// 구역 주변 대기압 (bar): 프롤로그 38.0 -> 사건 발생 42.0 -> 평형(100.0) 향해 서서히 상승
    pub ambient_pressure: f32,
    /// 카일의 아르곤 폐 차압 잔량 (%): 100.0 -> 이동/조사 시 소모, 충전소에서 100% 복구
    pub lung_pressure: f32,
    /// 외부 세슘 기준 시계 (자정 기준 분, 프롤로그 205.0 = 03:25, 사건 220.0 = 03:40)
    pub external_minutes: f32,
    /// 충전소에서 폐 통을 교체한 횟수
    pub refill_count: u32,
    /// 이동 타일 누적 카운터 (일정 걸음마다 미세 압력 변화)
    pub step_counter: u32,
    /// 5대 핵심 진실
    pub truths: MysteryTruths,
    /// 도달한 엔딩
    pub ending: Option<DemoEnding>,
    /// 저압 경고 로그 출력 여부 (중복 스팸 방지)
    pub warned_low_lung: bool,
    /// 시간 감속 첫 자각 여부
    pub noticed_time_dilation: bool,
    /// 데모 재시작 요청 플래그
    pub pending_restart: bool,
}

impl Default for MysteryState {
    fn default() -> Self {
        Self {
            phase: StoryPhase::Prologue,
            ambient_pressure: 38.0,
            lung_pressure: 100.0,
            external_minutes: 205.0, // 03:25 프롤로그 시작
            refill_count: 0,
            step_counter: 0,
            truths: MysteryTruths::default(),
            ending: None,
            warned_low_lung: false,
            noticed_time_dilation: false,
            pending_restart: false,
        }
    }
}

impl MysteryState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn is_prologue(&self) -> bool {
        self.phase == StoryPhase::Prologue
    }

    /// 프롤로그(03:25) -> 본편 수사(03:40) 사건 전환!
    pub fn transition_to_investigation(&mut self) {
        if self.phase == StoryPhase::Investigation {
            return;
        }
        self.phase = StoryPhase::Investigation;
        self.ambient_pressure = self.ambient_pressure.max(42.0);
        self.external_minutes = 220.0; // 03:40 사건 발생 시각
    }

    /// 현재 대기압에 따른 외부 시계 가속 배율 (「숨」 원리: 대기압↑ -> 사고 감속 -> 외부 시계 가속)
    pub fn time_dilation_factor(&self) -> f32 {
        if self.phase == StoryPhase::Prologue {
            return 1.0;
        }
        if self.ambient_pressure >= 84.0 {
            8.0
        } else if self.ambient_pressure >= 70.0 {
            4.0
        } else if self.ambient_pressure >= 55.0 {
            2.0
        } else {
            1.0
        }
    }

    /// 현재 체감 차압 ΔP (bar)
    pub fn effective_dp_bar(&self) -> f32 {
        let lung_bar = 40.0 + (self.lung_pressure / 100.0) * 80.0;
        (lung_bar - self.ambient_pressure).max(2.0)
    }

    /// 주관 시간 진행 -> 대기압 상승 & 외부 시계 가속 반영
    pub fn advance_action(&mut self, subjective_mins: f32, pressure_delta: f32, lung_cost: f32) {
        if self.ending.is_some() {
            return;
        }
        if self.phase == StoryPhase::Prologue {
            // 프롤로그 중에는 03:36 / 40 bar를 넘기지 않고 차분히 긴장을 쌓는다
            self.external_minutes = (self.external_minutes + subjective_mins).min(216.0);
            self.ambient_pressure =
                (self.ambient_pressure + pressure_delta * 0.4).clamp(38.0, 40.0);
            self.drain_lung(lung_cost * 0.5);
            return;
        }
        let factor = self.time_dilation_factor();
        self.external_minutes += subjective_mins * factor;
        self.ambient_pressure = (self.ambient_pressure + pressure_delta).clamp(40.0, 92.0);
        self.drain_lung(lung_cost);
    }

    /// 한 걸음 이동 시 미세 소모
    pub fn on_player_step(&mut self) -> Option<&'static str> {
        if self.ending.is_some() {
            return None;
        }
        self.step_counter += 1;
        if self.step_counter.is_multiple_of(8) {
            self.advance_action(0.25, 0.25, 1.0);
            if self.lung_pressure <= 25.0 && !self.warned_low_lung {
                self.warned_low_lung = true;
                return Some(
                    "가슴 속 아르곤 폐의 차압이 25% 아래로 떨어졌다. 동쪽 {충전소}에서 새 폐 통으로 교체하는 편이 좋겠다.",
                );
            }
        }
        None
    }

    pub fn drain_lung(&mut self, cost: f32) {
        self.lung_pressure = (self.lung_pressure - cost).clamp(10.0, 100.0);
    }

    /// 충전소에서 폐 통 교체 (100% 복구 + 외부 시계 가속 체감!)
    pub fn refill_lung(&mut self) -> (String, String, f32) {
        let before = self.formatted_clock();
        let factor = self.time_dilation_factor();
        self.lung_pressure = 100.0;
        self.warned_low_lung = false;
        self.refill_count += 1;
        if self.phase == StoryPhase::Prologue {
            self.external_minutes = (self.external_minutes + 2.0).min(216.0);
        } else {
            self.external_minutes += 2.0 * factor;
            self.ambient_pressure = (self.ambient_pressure + 3.0).clamp(40.0, 92.0);
        }
        let after = self.formatted_clock();
        (before, after, factor)
    }

    /// HH:MM 형식 외부 시계 문자열
    pub fn formatted_clock(&self) -> String {
        let total_mins = (self.external_minutes.floor() as u32) % (24 * 60);
        let hh = total_mins / 60;
        let mm = total_mins % 60;
        format!("{:02}:{:02}", hh, mm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prologue_starts_at_0325_and_transitions_cleanly_to_0340() {
        let mut ms = MysteryState::default();
        assert_eq!(ms.phase, StoryPhase::Prologue);
        assert_eq!(ms.formatted_clock(), "03:25");
        assert_eq!(ms.time_dilation_factor(), 1.0);

        ms.transition_to_investigation();
        assert_eq!(ms.phase, StoryPhase::Investigation);
        assert_eq!(ms.formatted_clock(), "03:40");
        assert!(ms.ambient_pressure >= 42.0);
    }

    #[test]
    fn time_dilation_accelerates_as_ambient_pressure_rises() {
        let mut ms = MysteryState::default();
        ms.transition_to_investigation();
        assert_eq!(ms.formatted_clock(), "03:40");
        assert_eq!(ms.time_dilation_factor(), 1.0);

        ms.ambient_pressure = 60.0;
        assert_eq!(ms.time_dilation_factor(), 2.0);

        ms.ambient_pressure = 75.0;
        assert_eq!(ms.time_dilation_factor(), 4.0);

        ms.ambient_pressure = 88.0;
        assert_eq!(ms.time_dilation_factor(), 8.0);

        ms.advance_action(1.0, 0.0, 2.0);
        assert_eq!(ms.formatted_clock(), "03:48");
    }

    #[test]
    fn lung_refill_never_softlocks_and_restores_full_pressure() {
        let mut ms = MysteryState::default();
        ms.transition_to_investigation();
        ms.drain_lung(500.0);
        assert_eq!(ms.lung_pressure, 10.0);

        let (before, after, factor) = ms.refill_lung();
        assert_eq!(ms.lung_pressure, 100.0);
        assert_eq!(before, "03:40");
        assert_eq!(after, "03:42");
        assert_eq!(factor, 1.0);
    }
}
