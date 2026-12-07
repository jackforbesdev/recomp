use std::fs;
//use std::env;
use std::io::Read;

use crate::psx::exe::ParseError::HeaderTooSmall;

#[derive(Debug)]
pub enum ParseError {
    HeaderTooSmall,
    InvalidMagic,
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

pub fn read_file(name: &str) -> Option<Vec<u8>> {
    match fs::File::open(&name) {
        Ok (mut f) => {
            let mut buffer = Vec::new();
            match f.read_to_end(&mut buffer) {
                Ok(_) => Some(buffer),
                Err(_) => None
            }
        },
        Err(_) => {
            eprintln!("Unable to open file {}", &name);
            None
        }
    }
}

fn read_u32(file: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(file[offset..offset + 0x4].try_into().unwrap())
}

pub fn parse(file: &[u8]) -> Result<PsxExeHeader, ParseError> {
    if file.len() < 0x800 {
        Err(ParseError::HeaderTooSmall)
    }
    else if &file[0..8] != b"PS-X EXE"{
        Err(ParseError::InvalidMagic)
    }
    else {
        Ok(PsxExeHeader { 
            initial_pc: read_u32(file, 0x10), 
            initial_gp: read_u32(file, 0x14), 
            destination_address: read_u32(file, 0x18), 
            payload_size: read_u32(file, 0x1C), 
            data_address: read_u32(file, 0x20), 
            data_size: read_u32(file, 0x24), 
            bss_start: read_u32(file, 0x28), 
            bss_size: read_u32(file, 0x2C), 
            stack_base: read_u32(file, 0x30), 
            stack_offset: read_u32(file, 0x34) 
        })
    }
}