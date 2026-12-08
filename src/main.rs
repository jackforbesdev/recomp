use recomp::platform::psx::exe::{parse, read_file};

fn main() {
    let path = "local/crash-bandicoot-pal/extracted/SCES_003.44";

    match read_file(path) {
        Ok(buffer) => match parse(&buffer) {
            Ok(header) => println!("{:#X?}", header),
            Err(error) => eprintln!("Failed to parse executable: {:?}", error),
        },
        Err(error) => eprintln!("Failed to read executable: {}", error),
    }
}
