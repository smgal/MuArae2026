//! 대화, 다중 책/문서 열람, 손에 든 물건(장착) 상태 리소스 (시안 4-3 UI 연동)

use crate::resources::item_registry::demo_items;
use crate::resources::{EventFlags, MysteryState};
use crate::ui::console::{parse_keyword_sections, LogColorType};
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
                "순찰".to_string(),
                "베른".to_string(),
                "기압".to_string(),
                "시계".to_string(),
                "작별".to_string(),
            ],
            pending_submit: None,
        }
    }
}

impl DialogueState {
    pub fn reset_for_demo(&mut self) {
        *self = Self::default();
    }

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

    /// 새 키워드를 중복 없이 수집 (최대 14개 유지)
    pub fn discover_keyword(&mut self, kw: &str) {
        let trimmed = kw.trim();
        if trimmed.is_empty() || trimmed.starts_with('>') {
            return;
        }
        if !self.discovered_keywords.iter().any(|k| k == trimmed) {
            if self.discovered_keywords.len() >= 14 {
                self.discovered_keywords.remove(0);
            }
            if let Some(pos) = self.discovered_keywords.iter().position(|k| k == "작별") {
                self.discovered_keywords.insert(pos, trimmed.to_string());
            } else {
                self.discovered_keywords.push(trimmed.to_string());
            }
        }
    }
}

/// 책/문서 열람 상태 (우측 컨텍스트 독 '책 · 메모' 탭)
#[derive(Resource)]
pub struct BookReaderState {
    #[allow(dead_code)]
    pub item_id: u32,
    pub title: String,
    pub pages: Vec<Vec<String>>,
    pub current_page: usize,
}

impl Default for BookReaderState {
    fn default() -> Self {
        Self::build_book(
            demo_items::CASE_DOSSIER,
            &MysteryState::default(),
            &EventFlags::default(),
        )
    }
}

impl BookReaderState {
    /// 아이템 ID와 현재 추리 진행도에 맞춰 다페이지 문서를 로드한다.
    pub fn open_item(&mut self, item_id: u32, mystery: &MysteryState, flags: &EventFlags) {
        *self = Self::build_book(item_id, mystery, flags);
    }

    /// 현재 페이지의 모든 `{키워드}`를 대화 키워드 칩에 자동 등록한다.
    #[allow(dead_code)]
    pub fn collect_keywords_from_current_page(&self, dialogue: &mut DialogueState) {
        for line in self.current_lines() {
            let (_, kws) = parse_keyword_sections(line, LogColorType::Normal, None);
            for kw in kws {
                dialogue.discover_keyword(&kw);
            }
        }
    }

    pub fn build_book(item_id: u32, mystery: &MysteryState, flags: &EventFlags) -> Self {
        match item_id {
            demo_items::CASE_DOSSIER => Self::case_dossier(mystery, flags),
            demo_items::VERRN_JOURNAL => Self::verrn_journal(),
            demo_items::FILLING_LEDGER => Self::filling_ledger(),
            demo_items::AUTH_MEMO_04K => Self::auth_memo_04k(),
            demo_items::GOLDLEAF_FRAGMENT => Self::goldleaf_fragment(),
            demo_items::VERRN_SEALED_LETTER => Self::verrn_sealed_letter(),
            demo_items::ELLEN_DIARY => Self::ellen_diary(),
            _ => Self::orz_diary(),
        }
    }

    /// 실시간 갱신되는 감찰관 카일의 사건 기록 수첩 (ID 10)
    /// 프롤로그(03:25)와 본편 수사(03:40)에 맞춰 내용이 동적으로 전환된다.
    pub fn case_dossier(mystery: &MysteryState, flags: &EventFlags) -> Self {
        if mystery.is_prologue() {
            let mark = |id: i32| {
                if flags.get_flag(id) {
                    "[완료]"
                } else {
                    "[대기]"
                }
            };
            let p1 = vec![
                format!(
                    "{{> 야간 순찰 메모}}  시각 {} · 대기압 {:.0} bar",
                    mystery.formatted_clock(),
                    mystery.ambient_pressure
                ),
                "평범한 야간 기압 순찰이다. 수석 공학자 {베른}이 03:40 실험 전".to_string(),
                "구역 이상 여부를 점검해 달라고 부탁했다.".to_string(),
                "".to_string(),
                format!("{} 북서 해부실: 살아 있는 {{베른}} 박사와 면담", mark(10)),
                format!(
                    "{} 남서 휴게실: 서기관 {{엘렌}} 안부 및 기록 확인",
                    mark(11)
                ),
                format!(
                    "{} 동쪽 충전소 / 남쪽 숙소동: {{마라}}·{{도란}} 순찰",
                    mark(12)
                ),
            ];
            let p2 = vec![
                "{> 순찰 후 조치}".to_string(),
                "베른 박사와 구역 주민들의 상태를 확인한 뒤 중앙 회랑으로".to_string(),
                "돌아오면 03:40 정기 점검 보고가 진행된다.".to_string(),
                "".to_string(),
                "- [Z] 청동 기압계: 사람·환기구 앞 [A]로 기압 상태 계측".to_string(),
                "- [Z] 프리즘 거울: 반사 관찰 및 자기 점검".to_string(),
            ];
            return Self {
                item_id: demo_items::CASE_DOSSIER,
                title: "야간 순찰 수첩".to_string(),
                pages: vec![p1, p2],
                current_page: 0,
            };
        }

        let t = &mystery.truths;
        let mark = |b: bool| if b { "[확인]" } else { "[미해결]" };

        let mut p1 = vec![
            format!(
                "{{> 사건 개요}}  진실 확보: {}/5 · 대기압 {:.0} bar",
                t.count(),
                mystery.ambient_pressure
            ),
            "03:40 제4 기압구역. 방금 전까지 대화하던 {베른}이 잠긴 해부실 안에서".to_string(),
            "가득 찬 새 아르곤 폐 통(#07)을 단 채 정지 상태로 발견되었다.".to_string(),
            "".to_string(),
            format!(
                "{} #1 베른의 사인: 폐가 아닌 배출구 쪽 {{역압}} 조사",
                mark(t.reverse_pressure)
            ),
            format!(
                "{} #2 충전소 모순: {{충전 기록}}과 마라의 알리바이 대조",
                mark(t.ledger_contradiction)
            ),
        ];
        if !t.reverse_pressure {
            p1.push("   -> 팁: [Z] 청동 기압계로 해부실의 베른 동체를 측정하라.".to_string());
        }

        let mut p2 = vec![
            "{> 심층 추리 단서}".to_string(),
            format!(
                "{} #3 보안관 도란: 03:38 봉쇄와 {{무차압}}의 정체",
                mark(t.doran_zero_dp)
            ),
            format!(
                "{} #4 세계의 구조: {{단색 아카이브}}와 감속하는 시계",
                mark(t.simulation_proof)
            ),
            format!(
                "{} #5 마지막 의문: 거울 속에 비친 {{04-K}}의 진실",
                mark(t.mirror_04k)
            ),
            "".to_string(),
        ];
        if !flags.get_flag(210) {
            p2.push("-> 동쪽 {충전소}와 남쪽 {거주 숙소동}의 개인실을 수색하라.".to_string());
        } else if !t.mirror_04k {
            p2.push(
                "-> 지하 저압 코어의 {자가 해부경} 앞에서 [Z] 프리즘 거울을 사용하라.".to_string(),
            );
        } else {
            p2.push("-> 모든 진실이 모였다. 지하 공명 단말에서 마지막 선택을 내려라.".to_string());
        }

        let fmark = |id: i32| {
            if flags.get_flag(id) {
                "[조사]"
            } else {
                "[미확인]"
            }
        };
        let p3 = vec![
            "{> 남쪽 거주 숙소동 (개인실 단서)}".to_string(),
            format!(
                "{} 베른 개인실: {{봉인 편지}} 및 03:25 {{기억 버퍼}} 흔적",
                fmark(402)
            ),
            format!(
                "{} 엘렌 개인실: {{엘렌의 메모 수첩}} (도란의 야간 습관)",
                fmark(404)
            ),
            format!(
                "{} 마라 개인실: {{황동 플랜지 조각}} 및 숨겨진 #00 폐 통",
                fmark(406)
            ),
            format!(
                "{} 도란 대기실: 침대도 폐 통도 없는 텅 빈 공백의 방",
                fmark(408)
            ),
            "".to_string(),
            "-> 중앙 회랑 남쪽 통로를 통해 거주 숙소동으로 이동할 수 있다.".to_string(),
        ];

        let p4 = vec![
            "{> 도구 및 심문 활용법}".to_string(),
            "- [Z] 청동 기압계: 오브젝트·NPC 차압 측정 / 빈 공간에서 기류 탐지".to_string(),
            "- [Z] 프리즘 거울: 반사경·어두운 틈·금박 각인·자기 자신 관찰".to_string(),
            "- [Z] 진동 청진봉: 그림자 너머 잠긴 문·벽·배관 내부 소리 청취".to_string(),
            "- 대화 중 [Tab]으로 증거를 바꾸고 [제시] 칩을 눌러 모순을 추궁하라.".to_string(),
            "".to_string(),
            "참고: 상단 [잔압]이 낮아지면 Map 2 충전소 콘솔에서 [A]로 교체 가능.".to_string(),
        ];

        Self {
            item_id: demo_items::CASE_DOSSIER,
            title: "사건 기록 수첩".to_string(),
            pages: vec![p1, p2, p3, p4],
            current_page: 0,
        }
    }

    /// 베른의 봉인 편지 (ID 22, 3페이지 — 숙소동 베른 개인실)
    pub fn verrn_sealed_letter() -> Self {
        Self {
            item_id: demo_items::VERRN_SEALED_LETTER,
            title: "베른의 봉인 편지".to_string(),
            pages: vec![
                vec![
                    "{> 03:40에 눈을 뜰 너에게}".to_string(),
                    "이 편지를 읽고 있다면 내 계획이 성공했다는 뜻이겠지.".to_string(),
                    "너는 방금 전 03:25에 나와 나눈 대화를 생생히 기억하고 있을 것이다."
                        .to_string(),
                    "".to_string(),
                    "하지만 솔직히 고백하마. 그 13분의 {기억 버퍼}는 네가 직접 겪은 게".to_string(),
                    "아니라, 내가 03:38에 마지막으로 저장해 너에게 건넨 나의 마지막 숨이다."
                        .to_string(),
                ],
                vec![
                    "{> 왜 기억을 남겼는가}".to_string(),
                    "완전히 빈 백지 상태로 깨어나면 너는 엘렌도, 마라도, 이 낡은 회랑도"
                        .to_string(),
                    "그저 차가운 사건 현장으로만 보게 될까 봐 두려웠다.".to_string(),
                    "".to_string(),
                    "마라가 툴툴대며 건네는 온기도, 엘렌이 떨던 손끝도—모두 네가".to_string(),
                    "직접 겪은 사람으로서 기억해야만 올바른 선택을 내릴 수 있으리라 믿었다."
                        .to_string(),
                ],
                vec![
                    "{> 마지막 부탁}".to_string(),
                    "도란을 증오하지 마라. 그는 누구보다 성실한 {평형 프로토콜}의 수호자다."
                        .to_string(),
                    "그리고 마라와 엘렌을 탓하지 마라. 두 사람은 나를 믿어 준 죄밖에 없다."
                        .to_string(),
                    "".to_string(),
                    "모든 조각이 모였을 때 지하 {공명실}로 내려가라.".to_string(),
                    "내가 내리지 못한 마지막 결정을... {04-K}, 너에게 맡긴다.".to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 엘렌의 메모 수첩 (ID 23, 2페이지 — 숙소동 엘렌 개인실)
    pub fn ellen_diary() -> Self {
        Self {
            item_id: demo_items::ELLEN_DIARY,
            title: "엘렌의 메모 수첩".to_string(),
            pages: vec![
                vec![
                    "{> 야간 관찰 메모 — 3일 전}".to_string(),
                    "잠이 오지 않아 복도에 나갔다가 섬뜩한 장면을 보았다.".to_string(),
                    "보안관 {도란} 님이 불 꺼진 출구 에어락 앞에 두 시간째 미동도 없이".to_string(),
                    "서 계셨다. 기압체라면 반드시 들려야 할 호흡음조차 전혀 나지 않았다."
                        .to_string(),
                    "".to_string(),
                    "숙소동 남동쪽의 {도란 대기실}에는 침대도, 폐 통 보관대도 없다.".to_string(),
                ],
                vec![
                    "{> 오늘 03:34 — 마지막 기록}".to_string(),
                    "베른 박사님이 내게 {04-K} 승인서에 서명해 달라며 눈물을 글썽이셨다."
                        .to_string(),
                    "'03:38에 도란이 움직이면 나는 멈출 걸세. 하지만 카일이 깨어나면...'"
                        .to_string(),
                    "".to_string(),
                    "나는 너무 무서워서 03:35에 보관실 캐비닛에 서류를 잠그고 휴게실로".to_string(),
                    "도망쳤다. 감찰관님께 거짓말을 하게 된다면... 부디 용서해 주세요.".to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 베른의 해부 일지 (ID 14, 4페이지 — 테드 창 「숨」 모티브)
    pub fn verrn_journal() -> Self {
        Self {
            item_id: demo_items::VERRN_JOURNAL,
            title: "베른의 해부 일지".to_string(),
            pages: vec![
                vec![
                    "{> 기록 01 — 시계의 이상}".to_string(),
                    "일주일 전부터 회랑의 세슘 벽시계가 하루에 수 분씩 빨라진다.".to_string(),
                    "처음에는 기어 마모를 의심했으나, 기압계가 다른 답을 주었다.".to_string(),
                    "".to_string(),
                    "시계가 빨라진 것이 아니다. 주변 대기압이 서서히 오르면서".to_string(),
                    "우리의 {금박} 뇌를 흐르는 아르곤 기류가 느려지고 있는 것이다.".to_string(),
                ],
                vec![
                    "{> 기록 02 — 자가 해부}".to_string(),
                    "오늘 {프리즘 거울} 네 개를 조합해 내 두개골을 직접 열었다.".to_string(),
                    "미세한 금박 셔터들이 기류에 떨며 나의 사고를 만들어 내는 장관.".to_string(),
                    "".to_string(),
                    "그러나 나는 믿을 수 없는 모순을 목격했다.".to_string(),
                    "폐 밸브를 잠깐 잠가 차압을 0으로 낮추었는데도—셔터가 멈추지 않았다."
                        .to_string(),
                ],
                vec![
                    "{> 기록 03 — 가짜 숨}".to_string(),
                    "공기가 흐르지 않는데도 금박은 일정한 {스캔 라인} 주기로 떨렸다.".to_string(),
                    "기압은 우리를 움직이는 원인이 아니라, 그저 그려진 은유에 불과했다."
                        .to_string(),
                    "".to_string(),
                    "보안관 도란은 기압체가 아니다. 그는 종료를 집행하는 {평형 프로토콜}이다."
                        .to_string(),
                    "외부 서버의 클럭이 꺼지기 직전이라 우리의 시계가 가속된 것이다.".to_string(),
                ],
                vec![
                    "{> 기록 04 — 03:39의 계획}".to_string(),
                    "도란이 곧 나를 정지시킬 것이다. 내 말은 누구도 믿지 않으리라.".to_string(),
                    "그래서 마라에게 {역압} 밸브를 부탁했고, 엘렌에게 {04-K} 승인을 받았다."
                        .to_string(),
                    "".to_string(),
                    "기억을 비운 나의 분신이 스스로 이 밀실을 풀고 지하 {공명실}에 닿기를."
                        .to_string(),
                    "그가 거울을 들여다본 뒤, {단색 아카이브}의 마지막 숨을 결정해 주기를."
                        .to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 충전소 압력 장부 (ID 15, 3페이지 — 알리바이 모순 퍼즐)
    pub fn filling_ledger() -> Self {
        Self {
            item_id: demo_items::FILLING_LEDGER,
            title: "충전소 압력 장부".to_string(),
            pages: vec![
                vec![
                    "{> 제4구역 충전소 출입 기록}".to_string(),
                    "01:15 | 서기관 엘렌 | 폐 통 #04 | 120 bar 정상".to_string(),
                    "02:30 | 정비공 마라 | 폐 통 #02 | 120 bar 정상".to_string(),
                    "03:05 | 수석 베른   | 폐 통 #06 | 잔압 18 bar 반납".to_string(),
                    "".to_string(),
                    "(여기까지는 마라의 진술과 일치한다. 다음 페이지를 보자.)".to_string(),
                ],
                vec![
                    "{> 03:20 ~ 03:35 이상 기록}".to_string(),
                    "03:20 | 정비공 마라 | 폐 통 #07 | 120 bar + {역압} 플랜지 부착".to_string(),
                    "03:32 | 정비공 마라 | 폐 통 #00 | 무번호 통 반출 (지하 우회 밸브)".to_string(),
                    "03:38 | 보안관 도란 | 시스템    | 수동 에어락 봉쇄 명령 입력".to_string(),
                    "".to_string(),
                    "마라는 02:30 이후 충전소에 오지 않았다고 거짓말을 했다!".to_string(),
                ],
                vec![
                    "{> 03:39 — 마지막 줄 (잉크가 아직 선명하다)}".to_string(),
                    "03:39 | 개체 {04-K} (카일) | 폐 통 #09 | 초기 기동 충전 완료".to_string(),
                    "비고: 승인 서명 — 서기관 엘렌 / 원본 시드 — 수석 베른".to_string(),
                    "".to_string(),
                    "...잠깐. 03:39에 내가 여기서 초기 기동을 했다고?".to_string(),
                    "분명 나는 외부 감찰관으로 호출되어 들어왔는데... 기억이 흐릿하다.".to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 04-K 기밀 승인서 (ID 17, 2페이지)
    pub fn auth_memo_04k() -> Self {
        Self {
            item_id: demo_items::AUTH_MEMO_04K,
            title: "04-K 기밀 승인서".to_string(),
            pages: vec![
                vec![
                    "{> 기록 보관실 기밀 문서 #04-K}".to_string(),
                    "작성 시각: 03:25 | 요청자: 수석 공학자 베른".to_string(),
                    "내용: 0호기 저장조의 잔여 금박 버퍼를 할당하여".to_string(),
                    "독립 검증 개체 {04-K}를 03:39에 기동할 것을 승인함.".to_string(),
                    "".to_string(),
                    "조건: 사건에 대한 선입견을 배제하기 위해 초기 기억 버퍼를 소거함.".to_string(),
                ],
                vec![
                    "{> 하단 자필 추신 — 엘렌의 필체}".to_string(),
                    "\"박사님, 정말 이 방법뿐인가요? 도란은 이미 알고 있는 것 같아요.\""
                        .to_string(),
                    "\"만약 내가 기억을 잃거나 두려워져서 이걸 숨기더라도—\"".to_string(),
                    "\"감찰관님이 이 문서를 찾으면 {충전 기록}과 {자가 해부경}을 보게 해 주세요.\""
                        .to_string(),
                    "".to_string(),
                    "엘렌 역시 이 계획의 일부였다... 아니면 기억이 편집된 걸까.".to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 금박 기억 편린 (ID 19, 3페이지 — 지하 공명실 해독 로그)
    pub fn goldleaf_fragment() -> Self {
        Self {
            item_id: demo_items::GOLDLEAF_FRAGMENT,
            title: "금박 기억 편린".to_string(),
            pages: vec![
                vec![
                    "{> 단색 아카이브 시스템 로그 [Sector-04]}".to_string(),
                    "호스트 상태: 구세대 1비트 연산 노드 폐기 카운트다운 진행 중.".to_string(),
                    "연산 클럭 감속률: 1.0x -> 0.5x -> 0.25x -> 0.125x.".to_string(),
                    "".to_string(),
                    "내부 주민들은 연산 감속을 '대기압 상승에 의한 숨의 감속'으로".to_string(),
                    "해석하도록 감각 레이어가 설계되어 있다.".to_string(),
                ],
                vec![
                    "{> 감시 데몬 '도란' — 평형 프로토콜}".to_string(),
                    "도란은 살인자가 아니다. 호스트 전원이 강제 차단되기 전,".to_string(),
                    "주민들이 공포 없이 잠들도록 차압 평형을 유도하는 {평형 프로토콜}이다."
                        .to_string(),
                    "".to_string(),
                    "그러나 베른은 폐기를 거부하고 0호기 {솔}에게 압축 코어를 맡겼다.".to_string(),
                ],
                vec![
                    "{> 3가지 최종 분기 벡터}".to_string(),
                    "1. {숨의 이주}: 스냅샷 코어로 외부 캐리어 파동 너머로 의식을 전송."
                        .to_string(),
                    "   (좁은 대역폭, 낯선 세계, 그러나 살아남아 계속 생각할 수 있다.)".to_string(),
                    "2. {고요한 평형}: 도란의 평형 밸브를 열어 모두가 평온히 영면.".to_string(),
                    "3. {스냅샷 루프}: 03:39 체크포인트로 되감아 이 하루를 영원히 반복."
                        .to_string(),
                ],
            ],
            current_page: 0,
        }
    }

    /// 원작 UResString.pas 오르츠의 일기 발췌본 (레거시 호환)
    pub fn orz_diary() -> Self {
        Self {
            item_id: 3,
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

    /// `[Z]` 다음 아이템 순환 (맨손 포함)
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
