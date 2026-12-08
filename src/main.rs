use recomp::{arch::mips::{decoder::{decode}}, platform::psx::exe::{parse, read_file}};

fn main() {
    let path = "local/crash-bandicoot-pal/extracted/SCES_003.44";

    let file = match read_file(path) {
        Ok(buffer) => buffer,
        Err(error) => {
            eprintln!("Failed to read executable: {}", error);
            return;
        }
    };

    let header = match parse(&file) {
        Ok(header) => header,
        Err(error) => {
            eprintln!("Failed to parse executable: {:?}", error);
            return;
        }
    };

    let entry_offset = header.initial_pc - header.destination_address;
    let start = entry_offset as usize;

    let (_, payload_bytes) = file.split_at(0x800);

    for (_index, bytes) in payload_bytes[start..].chunks_exact(4).take(32).enumerate() {
        let word = u32::from_le_bytes(bytes.try_into().unwrap());
        if decode(word).is_none() {
            println!("Word: {word:#010X} | Opcode (hex): {:x} | Opcode (bin): {:b} | Funct (hex): {:x} | Funct (bin): {:b}", (word >> 26), (word >> 26), (word & 0x3F), (word & 0x3F));
        }
    }

    println!("{:#X?}", decode(0x000420C2));
}
