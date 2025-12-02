use std::fmt::Write;

fn dump_line(i: usize, data: &[u8]) -> String {
    let mut line = String::with_capacity(68);
    write!(line, "{i:08x}: ").unwrap();

    for (j, byte) in data.into_iter().enumerate() {
        write!(line, "{byte:02x}").unwrap();
        if j % 2 != 0 {
            line.push(' ');
        }
    }

    let n = line.len();
    if n < 50 {
        for _ in 0..50 - n {
            line.push(' ');
        }
    }

    line.push(' ');
    for byte in data.into_iter() {
        if (0x20..=0x7e).contains(byte) {
            line.push(*byte as char);
        } else {
            line.push('.');
        }
    }

    let n = line.len();
    if n < 67 {
        for _ in 0..67 - n {
            line.push(' ');
        }
    }

    line.push('\n');
    line
}

pub fn dump(data: &[u8]) -> String {
    data.chunks(16)
        .enumerate()
        .map(|(i, chunk)| dump_line(i, chunk))
        .collect::<String>()
}
