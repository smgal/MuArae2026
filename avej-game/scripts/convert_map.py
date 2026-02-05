#!/usr/bin/env python3
"""
원본 Pascal 맵 데이터를 JSON으로 변환하는 스크립트

사용법:
    python3 convert_map.py <map_id>
    
예시:
    python3 convert_map.py 1  # UMapData01.pas를 map01.json으로 변환
"""

import sys
import re
import json
from pathlib import Path

# 타일 상수 정의 (UConfig.pas에서 가져옴)
BLOCK_W_PITCH = 512 // 28  # 약 18

FLOOR_BASE = 0 * BLOCK_W_PITCH
FLOOR_INNER_TILE1 = FLOOR_BASE + 0
FLOOR_BOARD_BLOCK = FLOOR_BASE + 1
FLOOR_BOARD_BLOCK1 = FLOOR_BASE + 2
FLOOR_INNER_TILE2 = FLOOR_BASE + 3
FLOOR_INNER_TILE3 = FLOOR_BASE + 4
FLOOR_GREEN = FLOOR_BASE + 5
FLOOR_BLANK = FLOOR_BASE + 6
FLOOR_INNER_X = FLOOR_BASE + 7
FLOOR_INNER_TILE4 = FLOOR_BASE + 12
FLOOR_END = 1 * BLOCK_W_PITCH - 1 - 4

STAIRS_BASE = FLOOR_END + 1
STAIRS_DOWN_L = STAIRS_BASE + 0
STAIRS_DOWN_R = STAIRS_BASE + 1
STAIRS_UP_L = STAIRS_BASE + 2
STAIRS_UP_R = STAIRS_BASE + 3

WALL_BASE = 1 * BLOCK_W_PITCH
WALL_ARROW_LEFT = WALL_BASE + 3

OBJ_DOOR_BASE = 2 * BLOCK_W_PITCH
OBJ_DOOR_WINDOWED_CLOSE = OBJ_DOOR_BASE + 0
OBJ_DOOR_WINDOWED_OPEN = OBJ_DOOR_BASE + 1
OBJ_DOOR_CLOSE = OBJ_DOOR_BASE + 2
OBJ_DOOR_OPEN = OBJ_DOOR_BASE + 3
OBJ_DOOR_LOCKED_CLOSE = OBJ_DOOR_BASE + 4
OBJ_DOOR_LOCKED_OPEN = OBJ_DOOR_BASE + 5
OBJ_DOOR_NAMED_CLOSE = OBJ_DOOR_BASE + 6
OBJ_DOOR_NAMED_OPEN = OBJ_DOOR_BASE + 7
OBJ_WINDOW = OBJ_DOOR_BASE + 8

OBJ_BASE = 3 * BLOCK_W_PITCH
OBJ_FLOWERPOT = OBJ_BASE + 0
OBJ_TABLE_V = OBJ_BASE + 1
OBJ_CHAIR_LEFT = OBJ_BASE + 2
OBJ_CABINET = OBJ_BASE + 3
OBJ_TABLE_LEFT = OBJ_BASE + 4
OBJ_TABLE_CENTER = OBJ_BASE + 5
OBJ_TABLE_RIGHT = OBJ_BASE + 6
OBJ_DESK = OBJ_BASE + 7
OBJ_BED = OBJ_BASE + 8
OBJ_TELEVISION = OBJ_BASE + 9
OBJ_TABLE = OBJ_BASE + 10
OBJ_BOOKCASE = OBJ_BASE + 11
OBJ_STOOL = OBJ_BASE + 12
OBJ_CHAIR_RIGHT = OBJ_BASE + 13
OBJ_CHAIR_DOWN = OBJ_BASE + 14
OBJ_BOX_OPEN = OBJ_BASE + 15
OBJ_BOX_CLOSE = OBJ_BASE + 16
OBJ_TREE1 = OBJ_BASE + 17
OBJ_TREE2 = OBJ_BASE + 18
OBJ_PANEL1 = OBJ_BASE + 19
OBJ_PANEL2 = OBJ_BASE + 20
OBJ_PILLAR = OBJ_BASE + 21


def char_to_tile(c: str) -> int:
    """문자를 타일 ID로 변환 (s_DefaultChar2Map 함수 기반)"""
    if len(c) == 0:
        return FLOOR_INNER_TILE1
    
    c = c[0]
    
    # Floor
    if c == ' ':
        return FLOOR_INNER_TILE1
    elif c == '.':
        return FLOOR_BOARD_BLOCK
    elif c == ',':
        return FLOOR_BOARD_BLOCK1
    elif c == ':':
        return FLOOR_INNER_TILE2
    elif c == ';':
        return FLOOR_GREEN
    elif ord(c) == 130:
        return FLOOR_INNER_TILE3
    elif ord(c) == 131:
        return FLOOR_BLANK
    elif ord(c) == 132:
        return FLOOR_INNER_X
    elif ord(c) == 133:
        return FLOOR_INNER_TILE4
    
    # Wall
    elif c == '+':
        return WALL_BASE + 0
    elif c == '%':
        return WALL_BASE + 1
    elif c == '=':
        return WALL_BASE + 2
    elif c == 'O':
        return WALL_BASE + 9
    elif c == '<':
        return WALL_ARROW_LEFT
    elif c == '(':
        return WALL_ARROW_LEFT + 2
    elif c == '{':
        return WALL_ARROW_LEFT + 4
    
    # Door & Window
    elif c == 'N':
        return OBJ_DOOR_NAMED_CLOSE
    elif c == '#':
        return OBJ_DOOR_WINDOWED_CLOSE
    elif c == '3':
        return OBJ_DOOR_WINDOWED_OPEN
    elif c == '*':
        return OBJ_DOOR_CLOSE
    elif c == '8':
        return OBJ_DOOR_OPEN
    elif c == '!':
        return OBJ_DOOR_LOCKED_CLOSE
    elif c == '1':
        return OBJ_DOOR_LOCKED_OPEN
    elif c == '@':
        return OBJ_WINDOW
    
    # Objects
    elif c == 'v':
        return OBJ_TELEVISION
    elif c == 'b':
        return OBJ_BED
    elif c == 'c':
        return OBJ_CHAIR_LEFT
    elif c == 'k':
        return OBJ_CABINET
    elif c == 't':
        return OBJ_TABLE
    elif c == 'f':
        return OBJ_FLOWERPOT
    elif c == 'B':
        return OBJ_BOOKCASE
    elif c == '[':
        return OBJ_DESK
    elif c == '|':
        return OBJ_DESK  # 파이프는 데스크의 일부로 처리
    elif c == ']':
        return OBJ_DESK
    elif c == '-':
        return OBJ_TABLE_V
    elif c == '"':
        return OBJ_CHAIR_RIGHT
    
    # Stairs
    elif c == 'U' or c == 'u':
        return STAIRS_UP_L
    elif c == 'W' or c == 'w':
        return STAIRS_DOWN_L
    
    # Default: floor
    else:
        return FLOOR_INNER_TILE1


def parse_map_data(pascal_file: Path, encoding: str = "utf-8") -> dict:
    """Pascal 파일에서 맵 데이터 파싱.
    assets/maps/*.pas 는 UTF-8로 두고 읽음.
    """
    content = pascal_file.read_text(encoding=encoding)
    
    # MAP_DATA_01 배열 찾기
    map_data_match = re.search(r'MAP_DATA_\d+:\s*array\[.*?\]\s*of\s*string\s*=\s*\((.*?)\);', content, re.DOTALL)
    if not map_data_match:
        raise ValueError(f"MAP_DATA 배열을 찾을 수 없습니다: {pascal_file}")
    
    map_strings = map_data_match.group(1)
    # 문자열 추출
    lines = []
    for line in map_strings.split('\n'):
        line = line.strip()
        if not line or line.startswith('//'):
            continue
        # 따옴표로 감싸진 문자열 추출
        matches = re.findall(r"'([^']*)'", line)
        if matches:
            lines.extend(matches)
    
    if not lines:
        raise ValueError(f"맵 데이터를 찾을 수 없습니다: {pascal_file}")
    
    # 타일 배열로 변환
    height = len(lines)
    width = max(len(line) for line in lines) if lines else 0
    
    tiles = []
    for line in lines:
        row = []
        for c in line:
            row.append(char_to_tile(c))
        # 너비 맞추기
        while len(row) < width:
            row.append(FLOOR_INNER_TILE1)
        tiles.append(row)
    
    # MAP_EVENT_01 배열 찾기 (배열 본문은 ); 로 끝나므로 greedy (.*) 사용)
    events = []
    event_match = re.search(r'MAP_EVENT_\d+:\s*array\[.*?\]\s*of\s*TMapEventDesc\s*=\s*\((.*)\);', content, re.DOTALL)
    if event_match:
        event_strings = event_match.group(1)
        # 이벤트 파싱 (더 유연한 패턴)
        # (pos: (x: 62; y: 13); eventType: etOpen; id: 6; flag: 10)
        event_pattern = r'\(pos:\s*\(x:\s*(\d+);\s*y:\s*(\d+)\);\s*eventType:\s*et(\w+);\s*id:\s*(-?\d+);\s*flag:\s*(-?\d+)\)'
        for match in re.finditer(event_pattern, event_strings):
            x, y, event_type, event_id, flag = match.groups()
            events.append({
                "pos": [int(x), int(y)],
                "event_type": event_type.lower(),
                "id": int(event_id),
                "flag": int(flag)
            })
    
    # MAP_NPC_01 배열 찾기 (배열 본문은 ); 로 끝나므로 greedy (.*) 사용)
    npcs = []
    npc_match = re.search(r'MAP_NPC_\d+:\s*array\[.*?\]\s*of\s*TMapNPCDesc\s*=\s*\((.*)\);', content, re.DOTALL)
    if npc_match:
        npc_strings = npc_match.group(1)
        # NPC 파싱 (name이 빈 문자열일 수 있음)
        # (charType: 0; pos: (x: 60; y: 13); name: '')
        npc_pattern = r'\(charType:\s*(\d+);\s*pos:\s*\(x:\s*(\d+);\s*y:\s*(\d+)\);\s*name:\s*\'([^\']*)\'\)'
        for match in re.finditer(npc_pattern, npc_strings):
            char_type, x, y, name = match.groups()
            # 주석 처리된 라인 건너뛰기 (해당 매치 직전 줄에 // 가 있으면 스킵)
            start = max(0, match.start() - 1)
            line_start = npc_strings.rfind('\n', 0, start) + 1
            if '//' in npc_strings[line_start:match.start()]:
                continue
            npcs.append({
                "char_type": int(char_type),
                "pos": [int(x), int(y)],
                "name": name
            })
    
    return {
        "map_id": 1,  # 파일명에서 추출 가능
        "width": width,
        "height": height,
        "tiles": tiles,
        "events": events,
        "npcs": npcs
    }


def main():
    if len(sys.argv) < 2:
        print("사용법: python3 convert_map.py <map_id>")
        print("예시: python3 convert_map.py 1")
        sys.exit(1)
    
    map_id = int(sys.argv[1])
    
    # 파일 경로: avej-game/assets/maps/mapNN.pas (UTF-8). 맵 7은 map_COSBEL01.pas
    script_dir = Path(__file__).parent
    project_root = script_dir.parent
    maps_dir = project_root / "assets" / "maps"
    if map_id == 7:
        pas_name = "map_COSBEL01.pas"
    else:
        pas_name = f"map{map_id:02d}.pas"
    pascal_file = maps_dir / pas_name

    if not pascal_file.exists():
        print(f"파일을 찾을 수 없습니다: {pascal_file}")
        sys.exit(1)
    
    # 맵 데이터 파싱
    try:
        map_data = parse_map_data(pascal_file)
        map_data["map_id"] = map_id
        
        # JSON 파일로 저장
        output_dir = project_root / "assets" / "maps"
        output_dir.mkdir(parents=True, exist_ok=True)
        output_file = output_dir / f"map{map_id:02d}.json"
        
        with open(output_file, 'w', encoding='utf-8') as f:
            json.dump(map_data, f, indent=2, ensure_ascii=False)
        
        print(f"✅ 맵 데이터 변환 완료: {output_file}")
        print(f"   크기: {map_data['width']}x{map_data['height']}")
        print(f"   이벤트: {len(map_data['events'])}개")
        print(f"   NPC: {len(map_data['npcs'])}개")
        
    except Exception as e:
        print(f"❌ 오류 발생: {e}")
        import traceback
        traceback.print_exc()
        sys.exit(1)


if __name__ == "__main__":
    main()
