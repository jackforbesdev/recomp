use super::instruction::Instruction;

pub fn decode(word: u32) -> Option<Instruction> {
    let rs: u8 = ((word >> 21) & 0b11111) as u8;
    let rt: u8 = ((word >> 16) & 0b11111) as u8;
    let rd: u8 = ((word >> 11) & 0b11111) as u8;
    let immediate: u16 = (word & 0b1111111111111111) as u16;

    match word >> 26 { // Primary opcode (Bit 26..31)
        0b001111 => Some(Instruction::Lui {rt, immediate}),
        0b001001 => Some(Instruction::Addiu { rs, rt, immediate }),
        0b101011 => Some(Instruction::Sw { rs, rt, immediate }),
        0b100011 => Some(Instruction::Lw { rs, rt, immediate }),
        0b000101 => Some(Instruction::Bne { rs, rt, immediate }),
        0b001000 => Some(Instruction::Addi { rs, rt, immediate }),
        0b000000 => {
            match word & 0x3F { // Secondary opcode (Bit 0..5) when Primary opcode = 0
                0b000000 => Some(Instruction::Sll { rt, rd, imm5: (((word >> 6) & 0b11111) as u8)}),
                0b000010  => Some(Instruction::Srl { rt, rd, imm5: (((word >> 6) & 0b11111) as u8)}),
                0b101011 => Some(Instruction::Sltu { rs, rt, rd }),
                0b100101 => Some(Instruction::Or { rs, rt, rd }),
                0b100011 => Some(Instruction::Subu { rs, rt, rd }),

                _ => None
            }
        }
        _ => None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_lui_operands() {
        assert!(matches!(
            decode(0x3C02_8005), 
            Some(Instruction::Lui { 
                rt: 2, 
                immediate: 0x8005 
            })
        ));
    }

    #[test]
    fn decodes_addiu_operands() {
        assert!(matches!(
            decode(0x2442_6270), 
            Some(Instruction::Addiu { 
                rs: 2,
                rt: 2, 
                immediate: 0x6270 
            })
        ));
    }

    #[test]
    fn decodes_sw_operands() {
        assert!(matches!(
            decode(0xAC400000), 
            Some(Instruction::Sw { 
                rs: 2,
                rt: 0, 
                immediate: 0x0 
            })
        ));
    }

    #[test]
    fn decodes_lw_operands() {
        assert!(matches!(
            decode(0x8C4260C8), 
            Some(Instruction::Lw { 
                rs: 2,
                rt: 2, 
                immediate: 0x60C8 
            })
        ));
    }

    #[test]
    fn decodes_bne_operands() {
        assert!(matches!(
            decode(0x1420FFFC), 
            Some(Instruction::Bne { 
                rs: 1,
                rt: 0, 
                immediate: 0xFFFC 
            })
        ));
    }

    #[test]
    fn decodes_addi_operands() {
        assert!(matches!(
            decode(0x2042FFF8), 
            Some(Instruction::Addi { 
                rs: 2,
                rt: 2, 
                immediate: 0xFFF8 
            })
        ));
    }

    #[test]
    fn decodes_sll_operands() {
        assert!(matches!(
            decode(0x00000000),
            Some(Instruction::Sll { 
                rt: 0, 
                rd: 0, 
                imm5: 0
            })
        ));
    }

    #[test]
    fn decodes_sltu_operands() {
        assert!(matches!(
            decode(0x0043082B),
            Some(Instruction::Sltu { 
                rs: 2,
                rt: 3, 
                rd: 1, 
            })
        ));
    }

    #[test]
    fn decodes_or_operands() {
        assert!(matches!(
            decode(0x0048E825),
            Some(Instruction::Or { 
                rs: 2,
                rt: 8, 
                rd: 0x1D, 
            })
        ));
    }

    #[test]
    fn decodes_subu_operands() {
        assert!(matches!(
            decode(0x00432823),
            Some(Instruction::Subu { 
                rs: 2,
                rt: 3, 
                rd: 5, 
            })
        ));
    }

    #[test]
    fn decodes_srl_operands() {
        assert!(matches!(
            decode(0x000420C2),
            Some(Instruction::Srl { 
                rt: 4, 
                rd: 4, 
                imm5: 3
            })
        ));
    }

    #[test]
    fn returns_none_for_unsupported_opcode() {
        assert!(decode(0x0800_0000).is_none());
    }
}