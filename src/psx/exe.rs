use std::fs;

// PSX-EXE headers must be 0x800 bytes
const HEADER_SIZE: usize = 0x800;

// Payloads in a PSX-EXE file must be a multiple of 0x800
const PAYLOAD_ALIGNMENT: usize = 0x800;

#[derive(Debug)]
pub enum ParseError {
    HeaderTooSmall,
    InvalidMagic,
    PayloadSizeMismatch,
    UnalignedPayload,
    NonZeroReservedBytes,
    EmptyPayload,
}

#[derive(Debug)]
pub struct PsxExeHeader {
    pub initial_pc: u32,
    pub initial_gp: u32,
    pub destination_address: u32,
    pub payload_size: u32,
    pub data_address: u32,
    pub data_size: u32,
    pub bss_start: u32,
    pub bss_size: u32,
    pub stack_base: u32,
    pub stack_offset: u32,
}

pub fn read_file(name: &str) -> std::io::Result<Vec<u8>> {
    fs::read(name)
}

fn read_u32(file: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(file[offset..offset + 0x4].try_into().unwrap())
}

pub fn parse(file: &[u8]) -> Result<PsxExeHeader, ParseError> {
    if file.len() < HEADER_SIZE {
        return Err(ParseError::HeaderTooSmall);
    }
    let (header_bytes, payload_bytes) = file.split_at(HEADER_SIZE);

    // All PSX-EXE files begin with magic bytes translating to "PS-X EXE"
    if &header_bytes[0..8] != b"PS-X EXE" {
        return Err(ParseError::InvalidMagic);
    }

    let header: PsxExeHeader = PsxExeHeader {
        initial_pc: read_u32(header_bytes, 0x10),
        initial_gp: read_u32(header_bytes, 0x14),
        destination_address: read_u32(header_bytes, 0x18),
        payload_size: read_u32(header_bytes, 0x1C),
        data_address: read_u32(header_bytes, 0x20),
        data_size: read_u32(header_bytes, 0x24),
        bss_start: read_u32(header_bytes, 0x28),
        bss_size: read_u32(header_bytes, 0x2C),
        stack_base: read_u32(header_bytes, 0x30),
        stack_offset: read_u32(header_bytes, 0x34),
    };

    validate(header_bytes, payload_bytes, header)
}

fn validate(
    header_bytes: &[u8],
    payload_bytes: &[u8],
    header: PsxExeHeader,
) -> Result<PsxExeHeader, ParseError> {
    let actual_payload_size = payload_bytes.len();

    if actual_payload_size != header.payload_size as usize {
        Err(ParseError::PayloadSizeMismatch)
    } else if !actual_payload_size.is_multiple_of(PAYLOAD_ALIGNMENT) {
        Err(ParseError::UnalignedPayload)
    } else if !header_bytes[0x38..0x4C].iter().all(|&n| n == 0) {
        Err(ParseError::NonZeroReservedBytes)
    } else if actual_payload_size == 0 {
        Err(ParseError::EmptyPayload)
    } else {
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_executable() -> Vec<u8> {
        let mut file: Vec<u8> = vec![0u8; 0x1000];

        file[0..8].copy_from_slice(b"PS-X EXE");

        file[0x10..0x14].copy_from_slice(&0x80010020u32.to_le_bytes());

        file[0x14..0x18].copy_from_slice(&0x80010040u32.to_le_bytes());

        file[0x18..0x1C].copy_from_slice(&0x80010000u32.to_le_bytes());

        file[0x1C..0x20].copy_from_slice(&0x800u32.to_le_bytes());

        file[0x20..0x24].copy_from_slice(&0x0u32.to_le_bytes());

        file[0x24..0x28].copy_from_slice(&0x0u32.to_le_bytes());

        file[0x28..0x2C].copy_from_slice(&0x80010800u32.to_le_bytes());

        file[0x2C..0x30].copy_from_slice(&0x100u32.to_le_bytes());

        file[0x30..0x34].copy_from_slice(&0x801FFF00u32.to_le_bytes());

        file[0x34..0x38].copy_from_slice(&0x80u32.to_le_bytes());

        file
    }

    #[test]
    fn reject_short_header() {
        let file = vec![0u8; 0x7FF];

        assert!(matches!(parse(&file), Err(ParseError::HeaderTooSmall)));
    }

    #[test]
    fn parses_valid_executable() {
        let file: Vec<u8> = valid_executable();
        let header: PsxExeHeader = parse(&file).unwrap();

        assert_eq!(header.initial_pc, 0x80010020);
        assert_eq!(header.initial_gp, 0x80010040);
        assert_eq!(header.destination_address, 0x80010000);
        assert_eq!(header.payload_size, 0x800);
        assert_eq!(header.data_address, 0x0);
        assert_eq!(header.data_size, 0x0);
        assert_eq!(header.bss_start, 0x80010800);
        assert_eq!(header.bss_size, 0x100);
        assert_eq!(header.stack_base, 0x801FFF00);
        assert_eq!(header.stack_offset, 0x80);
    }

    #[test]
    fn reject_invalid_magic() {
        let mut file: Vec<u8> = valid_executable();

        // Change to invalid magic
        file[0..8].copy_from_slice(b"PS-V EXE");

        assert!(matches!(parse(&file), Err(ParseError::InvalidMagic)));
    }

    #[test]
    fn reject_truncated_payload() {
        let mut file: Vec<u8> = valid_executable();
        file.pop();

        assert!(matches!(parse(&file), Err(ParseError::PayloadSizeMismatch)));
    }

    #[test]
    fn reject_excess_payload() {
        let mut file: Vec<u8> = valid_executable();
        file.push(0);

        assert!(matches!(parse(&file), Err(ParseError::PayloadSizeMismatch)));
    }

    #[test]
    fn reject_unaligned_payload() {
        let mut file: Vec<u8> = valid_executable();
        file.push(0);

        file[0x1C..0x20].copy_from_slice(&0x801u32.to_le_bytes());

        assert!(matches!(parse(&file), Err(ParseError::UnalignedPayload)));
    }

    #[test]
    fn reject_non_zero_reserved_bytes() {
        for offset in 0x38..0x4C {
            let mut file: Vec<u8> = valid_executable();

            file[offset] = 1;

            assert!(
                matches!(parse(&file), Err(ParseError::NonZeroReservedBytes)),
                "Failed at offset {:#X}",
                offset
            );
        }
    }

    #[test]
    fn reject_empty_file() {
        let file: Vec<u8> = Vec::new();

        assert!(matches!(parse(&file), Err(ParseError::HeaderTooSmall)));
    }

    #[test]
    fn reject_empty_payload() {
        let mut file: Vec<u8> = valid_executable();
        file.truncate(0x800);

        file[0x1C..0x20].copy_from_slice(&0x0u32.to_le_bytes());

        assert!(matches!(parse(&file), Err(ParseError::EmptyPayload)));
    }

    #[test]
    fn reject_max_declared_payload() {
        let mut file: Vec<u8> = valid_executable();

        file[0x1C..0x20].copy_from_slice(&u32::MAX.to_le_bytes());

        assert!(matches!(parse(&file), Err(ParseError::PayloadSizeMismatch)));
    }

    #[test]
    fn accept_reserved_boundary() {
        for offset in [0x37, 0x4C] {
            let mut file = valid_executable();
            file[offset] = 1;

            assert!(parse(&file).is_ok(), "Failed at offset {:#X}", offset);
        }
    }
}
