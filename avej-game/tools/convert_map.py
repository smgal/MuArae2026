#!/usr/bin/env python3
"""
ASCII to WideString Map Converter

Converts ASCII map data to WideString format using the character mapping
table from UTileMap.pas.
"""

# Character mapping from UTileMap.pas TABLE array (lines 455-508)
ASCII_TO_WIDESTRING = {
    '+': '▦',
    '=': '▤',
    '%': '▩',
    'O': '▥',
    '<': '◁',
    '(': '＜',
    '{': '≪',
    ' ': '　',  # Full-width space
    '.': '▣',
    ',': '⊙',
    ':': '▒',
    ';': '∴',
    # chr(130), chr(132), chr(133) - special characters, skipping for now
    'N': 'Ｎ',  # Full-width N
    '#': '＃',  # Full-width #
    '3': '３',  # Full-width 3
    '*': '＊',  # Full-width *
    '8': '８',  # Full-width 8
    '!': '！',  # Full-width !
    '1': '１',  # Full-width 1
    '@': '□',
    'f': '♧',
    'T': 'Ⅱ',
    'c': '∂',
    'h': '￡',
    'H': '￥',
    'k': '◆',
    'C': 'п',
    '[': '〔',
    '|': '‡',
    ']': '〕',
    'd': '∏',
    'b': 'Œ',
    'v': '♀',
    't': '〓',
    'B': '◇',
    '-': '≠',
    '"': '€',
    'X': 'Ⅹ',
    'x': 'ⅹ',
    '/': '♣',
    '\\': '♠',
    'P': '㉺',
    'p': '㈚',
    'I': '▲',
    'U': '↖',
    'u': '↗',
    'W': '↙',
    'w': '↘',
}

def convert_ascii_to_widestring(ascii_line: str) -> str:
    """Convert a single ASCII map line to WideString format."""
    result = []
    for char in ascii_line:
        if char in ASCII_TO_WIDESTRING:
            result.append(ASCII_TO_WIDESTRING[char])
        else:
            # Unknown character, keep as is or use a placeholder
            print(f"Warning: Unknown character '{char}' (ord={ord(char)})")
            result.append(char)
    return ''.join(result)

def convert_map_data(ascii_lines: list[str]) -> list[str]:
    """Convert a list of ASCII map lines to WideString format."""
    return [convert_ascii_to_widestring(line) for line in ascii_lines]

def format_rust_string_array(lines: list[str], indent: str = "    ") -> str:
    """Format WideString lines as Rust string array."""
    rust_lines = []
    for line in lines:
        # Escape backslashes and quotes
        escaped = line.replace('\\', '\\\\').replace('"', '\\"')
        rust_lines.append(f'{indent}"{escaped}",')
    return '\n'.join(rust_lines)

if __name__ == '__main__':
    # Test with a simple example
    test_ascii = [
        '+++++++++++++++',
        '+             +',
        '+  N    *     +',
        '+++++++++++++++',
    ]
    
    print("ASCII to WideString Converter Test")
    print("=" * 50)
    print("\nASCII Input:")
    for line in test_ascii:
        print(f"  '{line}'")
    
    converted = convert_map_data(test_ascii)
    print("\nWideString Output:")
    for line in converted:
        print(f"  '{line}'")
    
    print("\nRust Format:")
    print(format_rust_string_array(converted))
