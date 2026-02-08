#![allow(dead_code)]
use bevy::prelude::*;

/// 시간 이벤트 구조체
/// 원본: TTimeEvent
#[derive(Debug, Clone, Copy)]
pub struct TimeEvent {
    /// 이벤트가 발생할 시간 (게임 틱, 절대 시간)
    pub event_tick: u64,
    /// 이벤트 ID
    pub event_id: i32,
}

/// 시간 이벤트 관리 리소스
/// 원본: TTileMapHeader.timeEvent 배열
#[derive(Resource)]
pub struct TimeEvents {
    /// 시간 이벤트 리스트 (시간 순서대로 정렬됨)
    pub events: Vec<TimeEvent>,
    /// 현재 게임 틱 (절대 시간)
    pub current_tick: u64,
    /// 최대 이벤트 수 (원본: MAX_TIME_EVENT = 10)
    pub max_events: usize,
    /// 시간 누적 (초 단위)
    pub accumulator: f32,
}

impl Default for TimeEvents {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeEvents {
    /// 새 시간 이벤트 리소스 생성
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            current_tick: 0,
            max_events: 10,
            accumulator: 0.0,
        }
    }

    /// 시간 흐름 업데이트 (delta_seconds: 지난 시간 초)
    /// 0.05초(20Hz)마다 1틱씩 증가시킵니다.
    pub fn update(&mut self, dt: f32) {
        self.accumulator += dt;
        while self.accumulator >= 0.05 {
            self.accumulator -= 0.05;
            self.increment_tick();
        }
    }

    /// 시간 이벤트 등록
    /// 원본: RegisterTimeEvent(reachedTick, eventId)
    /// reached_tick: 상대 시간 (현재 틱으로부터의 오프셋)
    pub fn register(&mut self, reached_tick: u64, event_id: i32) -> bool {
        // 최대 이벤트 수 체크
        if self.events.len() >= self.max_events {
            return false;
        }

        // 절대 틱 계산 (원본: reachedTick + g_refTick)
        let absolute_tick = self.current_tick + reached_tick;

        // 이벤트 추가
        self.events.push(TimeEvent {
            event_tick: absolute_tick,
            event_id,
        });

        // 시간 순서대로 정렬 (원본: 버블 정렬)
        // 가장 빠른 이벤트가 앞에 오도록 정렬
        self.events.sort_by_key(|e| e.event_tick);

        true
    }

    /// 시간 이벤트 체크 및 처리
    /// 원본: CheckTimeEvent(refTick)
    /// 반환: 처리된 이벤트 ID 목록
    pub fn check(&mut self) -> Vec<i32> {
        let mut processed_events = Vec::new();

        // 이벤트가 없으면 종료
        if self.events.is_empty() {
            return processed_events;
        }

        // 시간이 된 이벤트들을 처리
        while let Some(event) = self.events.first() {
            if event.event_tick > self.current_tick {
                break; // 아직 시간이 안 됨
            }

            // 이벤트 처리
            let event_id = event.event_id;
            processed_events.push(event_id);

            // 이벤트 제거 (원본: 배열에서 제거)
            self.events.remove(0);
        }

        processed_events
    }

    /// 게임 틱 증가
    pub fn increment_tick(&mut self) {
        self.current_tick += 1;
    }

    /// 게임 틱 설정
    pub fn set_tick(&mut self, tick: u64) {
        self.current_tick = tick;
    }
}
