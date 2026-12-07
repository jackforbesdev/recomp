use recomp::psx::exe::read_file;
use recomp::psx::exe::parse;

fn main() {
    let path = String::from("local/crash-bandicoot-pal/extracted/SCES_003.44");

    match read_file(&path) {
        Some(buffer) => {
            match parse(&buffer) {
                Ok(header) => println!("{:#X?}", header),
                Err(error) => eprintln!("{:?}", error),
            }
        },
        None => eprintln!("Failed to read executable")
    }
}