#[derive(Debug)]
pub enum Instruction {
    Lui {rt: u8, immediate: u16},
    Addiu {rs: u8, rt: u8, immediate: u16},
    Sw {rs: u8, rt: u8, immediate: u16},
    Lw {rs: u8, rt: u8, immediate: u16},
    Bne {rs: u8, rt: u8, immediate: u16},
    Addi {rs: u8, rt: u8, immediate: u16},
    Sll {rt: u8, rd: u8, imm5: u8},
    Sltu {rs: u8, rt: u8, rd: u8},
    Or {rs: u8, rt: u8, rd: u8},
    Subu {rs: u8, rt: u8, rd: u8},
    Srl {rt: u8, rd: u8, imm5: u8},

}