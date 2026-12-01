set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

new day year="2026":
    #!/usr/bin/env bash
    set -euo pipefail
    day="{{day}}"
    year="{{year}}"
    test "$day" -ge 1
    test "$day" -le 25
    dir="crates/$year/src/bin"
    mkdir -p "$dir"
    source="$dir/day$day.rs"
    input_dir="input/$year/$day"
    
    if ! test -e "$source"; then
        printf '%s\n' \
            'fn main() {' \
            "    let input = aoc::read_input_arg($year, $day).expect(\"could not read input\");" \
            '}' > "$source"
        printf '%s created\n' "$source"
    fi

    if ! test -e "$input_dir"; then
        mkdir -p "$input_dir"
        touch "$input_dir/real.txt" "$input_dir/sample.txt"
        printf "%s/{real,sample}.txt created\n" "$input_dir"
    fi
    

run day filename="real" year="2026":
    cargo run -p aoc-{{year}} --bin day{{day}} -- {{filename}}