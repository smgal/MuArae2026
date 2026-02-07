#!/usr/bin/env python3
"""
Convert map01, map02, map03 from Pascal ASCII format to Rust WideString format
"""

import re
from convert_map import convert_map_data, format_rust_string_array

def extract_pascal_map_data(filepath: str, map_name: str) -> list[str]:
    """Extract MAP_DATA array from Pascal file."""
    with open(filepath, 'r', encoding='utf-8') as f:
        content = f.read()
    
    # Find the MAP_DATA array
    pattern = rf'{map_name}:\s*array\[0\.\.(\d+)\]\s*of\s*string\s*=\s*\((.*?)\);'
    match = re.search(pattern, content, re.DOTALL)
    
    if not match:
        raise ValueError(f"Could not find {map_name} in {filepath}")
    
    array_content = match.group(2)
    
    # Extract quoted strings
    lines = []
    for line_match in re.finditer(r"'([^']*)'", array_content):
        lines.append(line_match.group(1))
    
    return lines

def main():
    maps_to_convert = [
        ('assets/maps/map01.pas', 'MAP_DATA_01', 'map01'),
        ('assets/maps/map02.pas', 'MAP_DATA_02', 'map02'),
        ('assets/maps/map03.pas', 'MAP_DATA_03', 'map03'),
    ]
    
    for pascal_file, map_name, output_name in maps_to_convert:
        try:
            print(f"\n{'='*60}")
            print(f"Converting {map_name} from {pascal_file}")
            print('='*60)
            
            # Extract ASCII map data
            ascii_lines = extract_pascal_map_data(pascal_file, map_name)
            print(f"Extracted {len(ascii_lines)} lines")
            
            # Convert to WideString
            widestring_lines = convert_map_data(ascii_lines)
            
            # Format as Rust array
            rust_code = format_rust_string_array(widestring_lines)
            
            # Write to output file
            output_file = f'tools/output_{output_name}_widestring.txt'
            with open(output_file, 'w', encoding='utf-8') as f:
                f.write(f"// Converted from {pascal_file} {map_name}\n")
                f.write(f"// Total lines: {len(widestring_lines)}\n\n")
                f.write("const MAP_DATA: &[&str] = &[\n")
                f.write(rust_code)
                f.write("\n];\n")
            
            print(f"✓ Converted successfully")
            print(f"✓ Output written to: {output_file}")
            
            # Show first few lines as preview
            print(f"\nPreview (first 3 lines):")
            for i, line in enumerate(widestring_lines[:3]):
                print(f"  Line {i}: '{line[:40]}...'")
                
        except FileNotFoundError:
            print(f"✗ File not found: {pascal_file}")
        except ValueError as e:
            print(f"✗ Error: {e}")
        except Exception as e:
            print(f"✗ Unexpected error: {e}")

if __name__ == '__main__':
    main()
