//! 256×256 심리스 대도시 건축 빌더 (`CityCanvas`)
//! 2400 A.D. 스타일의 대형 건물 외벽·창문·문·내부 방 구획·가구 배치·구역 영역(`ZoneRect`)을
//! 일관되고 안전하게 구성하기 위한 절차적 맵 캔버스.

use crate::maps::char_to_tile_id;
use crate::resources::map_data::{EventType, MapData, MapEvent, NPCSpawn, ZoneRect};
use bevy::prelude::*;
use std::collections::HashMap;

pub struct CityCanvas {
    pub map_id: u32,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Vec<u32>>,
    pub events: Vec<MapEvent>,
    pub npcs: Vec<NPCSpawn>,
    pub tile_labels: HashMap<(u32, u32), String>,
    pub zones: Vec<ZoneRect>,
}

#[allow(dead_code)]
impl CityCanvas {
    pub fn new(map_id: u32, width: u32, height: u32, fill_char: char) -> Self {
        let fill_id = char_to_tile_id(fill_char);
        Self {
            map_id,
            width,
            height,
            tiles: vec![vec![fill_id; width as usize]; height as usize],
            events: Vec::new(),
            npcs: Vec::new(),
            tile_labels: HashMap::new(),
            zones: Vec::new(),
        }
    }

    #[inline]
    pub fn set_id(&mut self, x: u32, y: u32, tile_id: u32) {
        if x < self.width && y < self.height {
            self.tiles[y as usize][x as usize] = tile_id;
        }
    }

    #[inline]
    pub fn set(&mut self, x: u32, y: u32, ch: char) {
        self.set_id(x, y, char_to_tile_id(ch));
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> u32 {
        if x < self.width && y < self.height {
            self.tiles[y as usize][x as usize]
        } else {
            0
        }
    }

    /// 사각형 내부 채우기 (양 끝 포함)
    pub fn fill_rect(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, ch: char) {
        let id = char_to_tile_id(ch);
        let max_x = x1.min(self.width.saturating_sub(1));
        let max_y = y1.min(self.height.saturating_sub(1));
        for y in y0..=max_y {
            for x in x0..=max_x {
                self.tiles[y as usize][x as usize] = id;
            }
        }
    }

    /// 사각형 외곽 테두리 그리기 (양 끝 포함)
    pub fn stroke_rect(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, ch: char) {
        self.hline(x0, x1, y0, ch);
        self.hline(x0, x1, y1, ch);
        self.vline(x0, y0, y1, ch);
        self.vline(x1, y0, y1, ch);
    }

    /// 수평선 (x0..=x1)
    pub fn hline(&mut self, x0: u32, x1: u32, y: u32, ch: char) {
        let id = char_to_tile_id(ch);
        if y >= self.height {
            return;
        }
        let max_x = x1.min(self.width.saturating_sub(1));
        for x in x0..=max_x {
            self.tiles[y as usize][x as usize] = id;
        }
    }

    /// 수직선 (y0..=y1)
    pub fn vline(&mut self, x: u32, y0: u32, y1: u32, ch: char) {
        let id = char_to_tile_id(ch);
        if x >= self.width {
            return;
        }
        let max_y = y1.min(self.height.saturating_sub(1));
        for y in y0..=max_y {
            self.tiles[y as usize][x as usize] = id;
        }
    }

    /// 건물 외벽 + 내부 바닥 골조 생성
    pub fn build_shell(
        &mut self,
        x0: u32,
        y0: u32,
        x1: u32,
        y1: u32,
        wall_ch: char,
        floor_ch: char,
    ) {
        self.fill_rect(x0, y0, x1, y1, floor_ch);
        self.stroke_rect(x0, y0, x1, y1, wall_ch);
    }

    /// 외벽 수평 구간에 일정 간격으로 창문(`□`) 뚫기 (거리에서 실내가 투과되어 보임)
    pub fn window_row(&mut self, x0: u32, x1: u32, y: u32, step: u32) {
        let mut x = x0;
        while x <= x1 {
            self.set(x, y, '□');
            x += step.max(1);
        }
    }

    /// 외벽 수직 구간에 일정 간격으로 창문(`□`) 뚫기
    pub fn window_col(&mut self, x: u32, y0: u32, y1: u32, step: u32) {
        let mut y = y0;
        while y <= y1 {
            self.set(x, y, '□');
            y += step.max(1);
        }
    }

    /// 심리스 워크인 문 설치 (`[A]`로 즉시 개폐되며 그림자가 걷히고 걸어 들어갈 수 있음)
    pub fn door(&mut self, x: u32, y: u32, windowed: bool, label: Option<&str>) {
        self.set(x, y, if windowed { '＃' } else { '＊' });
        if let Some(lbl) = label {
            self.label(x, y, lbl);
        }
    }

    /// 2칸 폭 이중문(로비·아케이드·공장 대형 출입구)
    pub fn double_door_h(&mut self, x: u32, y: u32, windowed: bool, label: Option<&str>) {
        self.door(x, y, windowed, label);
        self.door(x + 1, y, windowed, label);
    }

    /// 2칸 세로 이중문
    pub fn double_door_v(&mut self, x: u32, y: u32, windowed: bool, label: Option<&str>) {
        self.door(x, y, windowed, label);
        self.door(x, y + 1, windowed, label);
    }

    /// 유니코드/아스키 건축 도면 스탬프 (ASCII 공백 `' '`은 기존 타일 유지)
    pub fn stamp(&mut self, ox: u32, oy: u32, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                self.set(ox + dx as u32, oy + dy as u32, ch);
            }
        }
    }

    pub fn label(&mut self, x: u32, y: u32, text: impl Into<String>) {
        self.tile_labels.insert((x, y), text.into());
    }

    pub fn add_event(&mut self, x: u32, y: u32, event_type: EventType, id: i32, flag: i32) {
        self.events.push(MapEvent {
            pos: (x, y),
            event_type,
            id,
            flag,
        });
    }

    pub fn add_event_labeled(
        &mut self,
        x: u32,
        y: u32,
        event_type: EventType,
        id: i32,
        flag: i32,
        lbl: impl Into<String>,
    ) {
        self.add_event(x, y, event_type, id, flag);
        self.label(x, y, lbl);
    }

    pub fn add_npc(&mut self, x: u32, y: u32, char_type: i32, name: impl Into<String>) -> i32 {
        let idx = self.npcs.len() as i32;
        self.npcs.push(NPCSpawn {
            pos: (x, y),
            char_type,
            name: name.into(),
            patrol_waypoints: Vec::new(),
            patrol_interval: 0.0,
            is_android: false,
        });
        idx
    }

    pub fn add_patrol_npc(
        &mut self,
        x: u32,
        y: u32,
        char_type: i32,
        name: impl Into<String>,
        waypoints: Vec<(u32, u32)>,
        interval: f32,
        is_android: bool,
    ) -> i32 {
        let idx = self.npcs.len() as i32;
        self.npcs.push(NPCSpawn {
            pos: (x, y),
            char_type,
            name: name.into(),
            patrol_waypoints: waypoints,
            patrol_interval: interval,
            is_android,
        });
        idx
    }

    pub fn add_zone(
        &mut self,
        x0: u32,
        y0: u32,
        x1: u32,
        y1: u32,
        name: impl Into<String>,
        district: impl Into<String>,
    ) {
        self.zones.push(ZoneRect {
            x0,
            y0,
            x1,
            y1,
            name: name.into(),
            district: district.into(),
        });
    }

    /// 2400 A.D. 스타일 개인 사무실 내부 가구 배치 (책상·의자·단말·서류함·화분)
    /// `x0..=x1, y0..=y1`은 벽 안쪽 실내 영역 (최소 5×4 권장)
    pub fn furnish_office(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 3 || y1 < y0 + 2 {
            return;
        }
        self.set(x0, y0, '◆');
        self.set(x0 + 1, y0, '■');
        self.set(x1, y0, '◇');
        let mid_x = (x0 + x1) / 2;
        let mid_y = (y0 + y1) / 2;
        self.set(mid_x, mid_y, '∏');
        if mid_y > y0 {
            self.set(mid_x, mid_y - 1, 'п');
        }
        if x1 >= x0 + 4 && y1 >= y0 + 3 {
            self.set(x0, y1, '♧');
        }
    }

    /// 2400 A.D. 스타일 숙박/여관 객실 내부 배치 (침대·책상·의자·옷장·거울)
    pub fn furnish_guest_room(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 3 || y1 < y0 + 2 {
            return;
        }
        self.set(x0, y0, 'Œ');
        self.set(x0 + 2, y0, '∏');
        self.set(x0 + 2, y0 + 1, 'п');
        self.set(x1, y0, '◆');
        if x1 >= x0 + 4 {
            self.set(x1 - 1, y0, '◎');
        }
        if y1 >= y0 + 3 {
            self.set(x0, y1, 'Ⅱ');
        }
    }

    /// 2400 A.D. 스타일 개인 아파트 주거실 내부 배치 (침대·식탁·의자·책장·단말·옷장)
    pub fn furnish_apartment(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 4 || y1 < y0 + 3 {
            return;
        }
        self.set(x0, y0, 'Œ');
        self.set(x0 + 1, y0, '◆');
        self.set(x1 - 1, y0, '◇');
        self.set(x1, y0, '■');
        self.set(x0 + 1, y0 + 2, 'Ⅱ');
        self.set(x0 + 2, y0 + 2, 'п');
        if x1 >= x0 + 5 {
            self.set(x1, y0 + 2, '♧');
        }
    }

    /// 2400 A.D. 스타일 공장/발전소 기계실 배치 (바닥 배관·탱크·밸브·작업대·화물 상자)
    pub fn furnish_factory_bay(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 5 || y1 < y0 + 4 {
            return;
        }
        // 가로 바닥 배관
        self.hline(x0 + 1, x1 - 1, y0 + 1, '─');
        self.hline(x0 + 1, x1 - 1, y1 - 1, '─');
        // 저장조 & 밸브
        self.set(x0 + 1, y0, '●');
        self.set(x0 + 3, y0, '⊕');
        self.set(x1 - 1, y0, '●');
        self.set(x0 + 2, y1, '★');
        self.set(x1 - 2, y1, '■');
        // 중앙 설비 열 (통로 확보)
        let mid_y = (y0 + y1) / 2;
        if mid_y > y0 + 1 && mid_y < y1 - 1 {
            let mut x = x0 + 2;
            while x + 1 <= x1 - 1 {
                self.set(x, mid_y, '●');
                x += 3;
            }
        }
    }

    /// 2400 A.D. 스타일 창고/물류 격납고 배치 (화물 상자 열 + 통로)
    pub fn furnish_warehouse(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 4 || y1 < y0 + 3 {
            return;
        }
        let mut y = y0 + 1;
        while y <= y1.saturating_sub(1) {
            let mut x = x0 + 1;
            while x <= x1.saturating_sub(1) {
                if (x - x0) % 3 != 0 {
                    let ch = if (x + y) % 5 == 0 { 'Ⅹ' } else { 'ⅹ' };
                    self.set(x, y, ch);
                }
                x += 1;
            }
            y += 2;
        }
    }

    /// 2400 A.D. 스타일 대기실/민원 홀 (접수 카운터 + 의자 줄 + 화분)
    pub fn furnish_waiting_hall(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        if x1 < x0 + 5 || y1 < y0 + 4 {
            return;
        }
        // 상단 카운터
        self.hline(x0 + 1, x1 - 1, y0 + 1, '┳');
        // 하단 대기 의자 줄
        let chair_y = y1 - 1;
        let mut x = x0 + 1;
        while x <= x1 - 1 {
            if (x - x0) % 2 == 1 {
                self.set(x, chair_y, 'п');
            }
            x += 1;
        }
        self.set(x0, y0, '♧');
        self.set(x1, y0, '■');
    }

    /// 캔버스 결과를 Bevy 월드의 `MapData` 리소스에 일괄 반영
    pub fn apply_to_world(
        self,
        world: &mut World,
        location_name: impl Into<String>,
        spawn_pos: (u32, u32),
    ) {
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.map_id = self.map_id;
            md.location_name = location_name.into();
            md.spawn_pos = Some(spawn_pos);
            md.width = self.width;
            md.height = self.height;
            md.tiles = self.tiles;
            md.events = self.events;
            md.npcs = self.npcs;
            md.tile_labels = self.tile_labels;
            md.zones = self.zones;
        }
    }
}
