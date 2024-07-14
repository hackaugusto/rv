const ISTYPE_MASK: u32 = 0b00000000_00000000_01110000_01111111;
const ITYPE_IMM_MASK: u32 = 0b11111111_11110000_00000000_00000000;
const RD_MASK: u32 = 0b00000000_00000000_00001111_10000000;
const RS1_MASK: u32 = 0b00000000_00001111_10000000_00000000;
const RS2_MASK: u32 = 0b00000001_11110000_00000000_00000000;
const RTYPE_MASK: u32 = 0b11111110_00000000_01110000_01111111;
const STYPE_HIGH_IMM_MASK: u32 = 0b11111110_00000000_00000000_00000000;
const STYPE_LOW_IMM_MASK: u32 = 0b00000000_00000000_00001111_10000000;
const UTYPE_IMM_MASK: u32 = 0b11111111_11111111_11110000_00000000;
const UTYPE_MASK: u32 = 0b00000000_00000000_00000000_01111111;
const SHIFT_AMOUNT_MASK: u32 = 0b00000001_11110000_00000000_00000000;
const JTYPE_BITS_1_10_IMM_MASK: u32 = 0b01111111_11100000_00000000_00000000;
const JTYPE_BIT_11_IMM_MASK: u32 = 0b00000000_00010000_00000000_00000000;
const JTYPE_BITS_12_19_IMM_MASK: u32 = 0b00000000_00001111_11110000_00000000;
const JTYPE_BIT_20_IMM_MASK: u32 = 0b10000000_00000000_00000000_00000000;
const BTYPE_BITS_1_4_IMM_MASK: u32 = 0b00000000_00000000_00001111_00000000;
const BTYPE_BITS_5_10_IMM_MASK: u32 = 0b01111110_00000000_00000000_00000000;
const BTYPE_BIT_11_IMM_MASK: u32 = 0b00000000_00000000_00000000_10000000;
const BTYPE_BIT_12_IMM_MASK: u32 = 0b10000000_00000000_00000000_00000000;
const IGNORE_LEAST_SIGNIFICANT_BIT: u32 = 0b11111111_11111111_11111111_11111110;

const BYTE: u32 = 0b00000000_00000000_00000000_11111111;
const HALF: u32 = 0b00000000_00000000_11111111_11111111;

mod encoding {
    pub const LOAD_FP: u32 = 0b00000000_00000000_00000000_00000111;
    pub const STORE_FP: u32 = 0b00000000_00000000_00000000_00100111;
    pub const AMO: u32 = 0b00000000_00000000_00000000_00101111;
    pub const MADD: u32 = 0b00000000_00000000_00000000_01000011;
    pub const MSUB: u32 = 0b00000000_00000000_00000000_01000111;
    pub const NMSUB: u32 = 0b00000000_00000000_00000000_01001011;
    pub const NMADD: u32 = 0b00000000_00000000_00000000_01001111;
    pub const LUI: u32 = 0b00000000_00000000_00000000_00110111;
    pub const AUIPC: u32 = 0b00000000_00000000_00000000_00010111;
    pub const JAL: u32 = 0b00000000_00000000_00000000_01101111;
    pub const JALR: u32 = 0b00000000_00000000_00000000_01100111;
    pub const BEQ: u32 = 0b00000000_00000000_00000000_01100011;
    pub const BNE: u32 = 0b00000000_00000000_00010000_01100011;
    pub const BLT: u32 = 0b00000000_00000000_01000000_01100011;
    pub const BGE: u32 = 0b00000000_00000000_01010000_01100011;
    pub const BLTU: u32 = 0b00000000_00000000_01100000_01100011;
    pub const BGEU: u32 = 0b00000000_00000000_01110000_01100011;
    /* LOAD */
    pub const LB: u32 = 0b00000000_00000000_00000000_00000011;
    pub const LH: u32 = 0b00000000_00000000_00010000_00000011;
    pub const LW: u32 = 0b00000000_00000000_00100000_00000011;
    pub const LBU: u32 = 0b00000000_00000000_01000000_00000011;
    pub const LHU: u32 = 0b00000000_00000000_01010000_00000011;
    /* STORE */
    pub const SB: u32 = 0b00000000_00000000_00000000_00100011;
    pub const SH: u32 = 0b00000000_00000000_00010000_00100011;
    pub const SW: u32 = 0b00000000_00000000_00100000_00100011;
    pub const ADDI: u32 = 0b00000000_00000000_00000000_00010011;
    pub const SLTI: u32 = 0b00000000_00000000_00100000_00010011;
    pub const SLTIU: u32 = 0b00000000_00000000_00110000_00010011;
    pub const XORI: u32 = 0b00000000_00000000_01000000_00010011;
    pub const ORI: u32 = 0b00000000_00000000_01100000_00010011;
    pub const ANDI: u32 = 0b00000000_00000000_01110000_00010011;
    pub const SLLI: u32 = 0b00000000_00000000_00010000_00010011;
    pub const SRLI: u32 = 0b00000000_00000000_01010000_00010011;
    pub const SRAI: u32 = 0b10000000_00000000_01010000_00010011;
    pub const ADD: u32 = 0b00000000_00000000_00000000_00110011;
    pub const SUB: u32 = 0b01000000_00000000_00000000_00110011;
    pub const SLL: u32 = 0b00000000_00000000_00010000_00110011;
    pub const SLT: u32 = 0b00000000_00000000_00100000_00110011;
    pub const SLTU: u32 = 0b00000000_00000000_00110000_00110011;
    pub const XOR: u32 = 0b00000000_00000000_01000000_00110011;
    pub const SRL: u32 = 0b00000000_00000000_01010000_00110011;
    pub const SRA: u32 = 0b01000000_00000000_01010000_00110011;
    pub const OR: u32 = 0b00000000_00000000_01100000_00110011;
    pub const AND: u32 = 0b00000000_00000000_01110000_00110011;
    /*
    pub const FENCE: u32 = 0b00000000_00000000_00000000_00001111;
    pub const FENCE.TSO: u32 = 0b00000000_00000000_00000000_00001111;
    pub const PAUSE: u32 = 0b00000000_00000000_00000000_00001111;
    pub const ECALL: u32 = 0b00000000_00000000_00000000_01110011;
    pub const EBREAK: u32 = 0b00000000_00000000_00000000_01110011;
     */

    pub const I_TYPE: [u32; 9] = [
        ADDI, SLTI, SLTIU, ANDI, ORI, XORI, SLLI, SRLI, JALR, /*, FENCE, ECALL, EBREAK*/
    ];
    // SRAI, -> function encoded in the immediate
    pub const U_TYPE: [u32; 2] = [LUI, AUIPC];
    pub const R_TYPE: [u32; 10] = [ADD, SLT, SLTU, AND, OR, XOR, SLL, SRL, SUB, SRA];
    pub const J_TYPE: [u32; 1] = [JAL];
    pub const B_TYPE: [u32; 6] = [BEQ, BNE, BLT, BLTU, BGE, BGEU];
    pub const S_TYPE: [u32; 0] = [];
}

/// Instruction representation used for the instruction cache.
///
/// Re-encoding the instructions to pack it in the smallest integer possible. The goal is to reduce
/// the cache size.
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
enum Instruction {
    ADD,
    ADDI,
    AND,
    ANDI,
    AUIPC,
    BEQ,
    BGE,
    BGEU,
    BLT,
    BLTU,
    BNE,
    JAL,
    JALR,
    LB,
    LBU,
    LH,
    LHU,
    LUI,
    LW,
    OR,
    ORI,
    SB,
    SH,
    SLL,
    SLLI,
    SLT,
    SLTI,
    SLTIU,
    SLTU,
    SRA,
    SRAI,
    SRL,
    SRLI,
    SUB,
    SW,
    XOR,
    XORI,

    /// Sentinel value, used when the instruction cache isn't populated
    TOBEDECODED = u8::MAX,
}

impl TryFrom<u32> for Instruction {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value & UTYPE_MASK {
            encoding::LUI => return Ok(Instruction::LUI),
            encoding::AUIPC => return Ok(Instruction::AUIPC),
            encoding::JAL => return Ok(Instruction::JAL),
            _ => (),
        };

        match value & ISTYPE_MASK {
            encoding::ADDI => return Ok(Instruction::ADDI),
            encoding::ANDI => return Ok(Instruction::ANDI),
            encoding::BEQ => return Ok(Instruction::BEQ),
            encoding::BGE => return Ok(Instruction::BGE),
            encoding::BGEU => return Ok(Instruction::BGEU),
            encoding::BLT => return Ok(Instruction::BLT),
            encoding::BLTU => return Ok(Instruction::BLTU),
            encoding::BNE => return Ok(Instruction::BNE),
            encoding::JALR => return Ok(Instruction::JALR),
            encoding::LB => return Ok(Instruction::LB),
            encoding::LBU => return Ok(Instruction::LBU),
            encoding::LH => return Ok(Instruction::LH),
            encoding::LHU => return Ok(Instruction::LHU),
            encoding::LW => return Ok(Instruction::LW),
            encoding::ORI => return Ok(Instruction::ORI),
            encoding::SB => return Ok(Instruction::SB),
            encoding::SH => return Ok(Instruction::SH),
            encoding::SLLI => return Ok(Instruction::SLLI),
            encoding::SLTI => return Ok(Instruction::SLTI),
            encoding::SLTIU => return Ok(Instruction::SLTIU),
            encoding::SRLI => {
                if value & encoding::SRAI == encoding::SRAI {
                    return Ok(Instruction::SRAI);
                } else {
                    return Ok(Instruction::SRLI);
                }
            }
            encoding::SW => return Ok(Instruction::SW),
            encoding::XORI => return Ok(Instruction::XORI),
            _ => (),
        };

        match value & RTYPE_MASK {
            encoding::ADD => Ok(Instruction::ADD),
            encoding::SUB => Ok(Instruction::SUB),
            encoding::SLL => Ok(Instruction::SLL),
            encoding::SLT => Ok(Instruction::SLT),
            encoding::SLTU => Ok(Instruction::SLTU),
            encoding::XOR => Ok(Instruction::XOR),
            encoding::SRL => Ok(Instruction::SRL),
            encoding::SRA => Ok(Instruction::SRA),
            encoding::OR => Ok(Instruction::OR),
            encoding::AND => Ok(Instruction::AND),
            _ => Err(()),
        }
    }
}

const fn reg<const MASK: u32>(value: u32) -> usize {
    (value & MASK >> MASK.trailing_zeros()) as usize
}

const fn imm<const MASK: u32>(value: u32) -> u32 {
    value & MASK >> MASK.trailing_zeros()
}

const fn s_imm(value: u32) -> u32 {
    let low = value & STYPE_LOW_IMM_MASK >> STYPE_LOW_IMM_MASK.trailing_zeros();
    let high = value
        & STYPE_HIGH_IMM_MASK
            >> (STYPE_HIGH_IMM_MASK.trailing_zeros() - STYPE_LOW_IMM_MASK.trailing_zeros());
    high & low
}

const fn j_imm(value: u32) -> u32 {
    let bits1_10 =
        ((value & JTYPE_BITS_1_10_IMM_MASK) >> JTYPE_BITS_1_10_IMM_MASK.trailing_zeros()) << 1;
    let bit11 = ((value & JTYPE_BIT_11_IMM_MASK) >> JTYPE_BIT_11_IMM_MASK.trailing_zeros()) << 11;
    let bits12_19 =
        ((value & JTYPE_BITS_12_19_IMM_MASK) >> JTYPE_BITS_12_19_IMM_MASK.trailing_zeros()) << 12;
    let bit20 = ((value & JTYPE_BIT_20_IMM_MASK) >> JTYPE_BIT_20_IMM_MASK.trailing_zeros()) << 20;

    bits1_10 | bit11 | bits12_19 | bit20
}

const fn b_imm(value: u32) -> u32 {
    let bits1_4 =
        ((value & BTYPE_BITS_1_4_IMM_MASK) >> BTYPE_BITS_1_4_IMM_MASK.trailing_zeros()) << 1;
    let bits5_10 =
        ((value & BTYPE_BITS_5_10_IMM_MASK) >> BTYPE_BITS_5_10_IMM_MASK.trailing_zeros()) << 5;
    let bit11 = ((value & BTYPE_BIT_11_IMM_MASK) >> BTYPE_BIT_11_IMM_MASK.trailing_zeros()) << 11;
    let bit12 = ((value & BTYPE_BIT_12_IMM_MASK) >> BTYPE_BIT_12_IMM_MASK.trailing_zeros()) << 12;

    bits1_4 | bits5_10 | bit11 | bit12
}

const fn sign_extend<const SIZE: u8>(value: u32) -> u32 {
    let sign = 1 << (SIZE - 1);
    let (res, _) = (value ^ sign).overflowing_sub(sign);
    res
}

struct State {
    /// Instruction counter.
    ///
    /// The value stored in this variable corresponds to `PC / 4`, since the program counter refers
    /// to a byte, and this refers to a instruction.
    ic: usize,

    regs: [u32; 32],

    memory: Vec<u32>,
}

enum EvalError {
    InvalidInstruction { offset: usize },
    UnalignedMemoryAccess { address: u32 },
}

pub fn eval(mut state: State, instructions: &[u32]) -> Result<State, EvalError> {
    let mut cache = Vec::with_capacity(instructions.len());
    cache.resize(instructions.len(), Instruction::TOBEDECODED);

    loop {
        // The instructions below use x0 as any other register, when used as a destination the
        // value `0` is overwritten. This ensures the value is restored to its value, otherwise the
        // instructions using x0 as a operand would behave incorrectly.
        state.regs[0] = 0;

        let ins = instructions[state.ic];

        match cache[state.ic] {
            Instruction::ADD => {
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                let (res, _) = rs1.overflowing_add(rs2);
                state.regs[reg::<RD_MASK>(ins)] = res;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::ADDI => {
                // Add with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let (res, _) = rs1.overflowing_add(imm);
                state.regs[reg::<RD_MASK>(ins)] = res;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::AND => {
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 & rs2;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::ANDI => {
                // And with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 & imm;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::AUIPC => {
                // Add upper immediate to PC
                let offset: usize = (ins & UTYPE_IMM_MASK).try_into().unwrap();
                state.ic = state.ic.wrapping_add(offset);
            }
            Instruction::BEQ => {
                // Branch equal
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];

                if rs1 == rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::BGE => {
                // Branch greater-than-equal signed
                let rs1 = state.regs[reg::<RS1_MASK>(ins)] as i32;
                let rs2 = state.regs[reg::<RS2_MASK>(ins)] as i32;

                if rs1 >= rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::BGEU => {
                // Branch greater-than-equal unsigned
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];

                if rs1 >= rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::BLT => {
                // Branch less-than signed
                let rs1 = state.regs[reg::<RS1_MASK>(ins)] as i32;
                let rs2 = state.regs[reg::<RS2_MASK>(ins)] as i32;

                if rs1 < rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::BLTU => {
                // Branch less-than unsigned
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];

                if rs1 < rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::BNE => {
                // Branch not equal
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];

                if rs1 != rs2 {
                    let imm = sign_extend::<12>(b_imm(ins));
                    let ic: u32 = state.ic.try_into().unwrap();
                    state.ic = ic.wrapping_add(imm).try_into().unwrap();
                } else {
                    state.ic = state.ic.wrapping_add(1);
                }
            }
            Instruction::JAL => {
                // Jump and link
                let ic: u32 = state.ic.try_into().unwrap();
                let imm = sign_extend::<20>(j_imm(ins));
                state.regs[reg::<RD_MASK>(ins)] = ic.wrapping_add(1);
                state.ic = ic.wrapping_add(imm).try_into().unwrap();
            }
            Instruction::JALR => {
                // Jump and link register
                let ic: u32 = state.ic.try_into().unwrap();
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let target = (rs1 + imm) & IGNORE_LEAST_SIGNIFICANT_BIT;
                state.regs[reg::<RD_MASK>(ins)] = ic.wrapping_add(1);
                state.ic = target.try_into().unwrap();
            }
            Instruction::LB => {
                // Load byte signed
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let byte = state.memory[usize::try_from(address).unwrap()] & BYTE;
                state.regs[reg::<RD_MASK>(ins)] = sign_extend::<8>(byte);
            }
            Instruction::LBU => {
                // Load byte unsigned
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let byte = state.memory[usize::try_from(address).unwrap()] & BYTE;
                state.regs[reg::<RD_MASK>(ins)] = byte;
            }
            Instruction::LH => {
                // Load half word signed
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let halfword = state.memory[usize::try_from(address).unwrap()] & HALF;
                state.regs[reg::<RD_MASK>(ins)] = sign_extend::<16>(halfword);
            }
            Instruction::LHU => {
                // Load half word unsigned
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let byte = state.memory[usize::try_from(address).unwrap()] & HALF;
                state.regs[reg::<RD_MASK>(ins)] = byte;
            }
            Instruction::LUI => {
                // Load upper immediate
                state.regs[reg::<RD_MASK>(ins)] = ins & UTYPE_IMM_MASK;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::LW => {
                // Load word
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let word = state.memory[usize::try_from(address).unwrap()];
                state.regs[reg::<RD_MASK>(ins)] = word;
            }
            Instruction::OR => {
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 | rs2;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::ORI => {
                // Or with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 | imm;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SB => {
                // Store byte
                let imm = sign_extend::<12>(s_imm(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let address = usize::try_from(address).unwrap();
                let original = state.memory[address] & !BYTE;
                state.memory[address] = original | (rs2 & BYTE);
            }
            Instruction::SH => {
                // Store half word
                let imm = sign_extend::<12>(s_imm(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let address = usize::try_from(address).unwrap();
                let original = state.memory[address] & !HALF;
                state.memory[address] = original | (rs2 & HALF);
            }
            Instruction::SW => {
                // Store word
                let imm = sign_extend::<12>(s_imm(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                let address = rs1.wrapping_add(imm);
                if address & 0b11 != 0 {
                    return Err(EvalError::UnalignedMemoryAccess { address });
                }
                let address = usize::try_from(address).unwrap();
                state.memory[address] = rs2;
            }
            Instruction::SLL => {
                // Shift left logical
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 << rs2;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SLLI => {
                // Shift left logical immediate
                let imm = imm::<SHIFT_AMOUNT_MASK>(ins);
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 << imm;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SLT => {
                // Set-less-than signed
                let rs1 = state.regs[reg::<RS1_MASK>(ins)] as i32;
                let rs2 = state.regs[reg::<RS2_MASK>(ins)] as i32;
                state.regs[reg::<RD_MASK>(ins)] = if rs1 < rs2 { 1 } else { 0 };
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SLTI => {
                // Set-less-than with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins)) as i32;
                let rs1 = state.regs[reg::<RS1_MASK>(ins)] as i32;
                state.regs[reg::<RD_MASK>(ins)] = if rs1 < imm { 1 } else { 0 };
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SLTIU => {
                // Set-less-than-unsigned with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = if rs1 < imm { 1 } else { 0 };
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SLTU => {
                // Set-less-than unsigned
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = if rs1 < rs2 { 1 } else { 0 };
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SRA => {
                // Shift right arithmetic
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1.rotate_right(rs2);
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SRAI => {
                // Shift right arithmetic immediate
                let imm = imm::<SHIFT_AMOUNT_MASK>(ins);
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1.rotate_right(imm);
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SRL => {
                // Shift right logical
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 >> rs2;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SRLI => {
                // Shift right logical immediate
                let imm = imm::<SHIFT_AMOUNT_MASK>(ins);
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 >> imm;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::SUB => {
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                let (res, _) = rs1.overflowing_sub(rs2);
                state.regs[reg::<RD_MASK>(ins)] = res;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::XOR => {
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                let rs2 = state.regs[reg::<RS2_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 ^ rs2;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::XORI => {
                // Xor with immediate
                let imm = sign_extend::<12>(imm::<ITYPE_IMM_MASK>(ins));
                let rs1 = state.regs[reg::<RS1_MASK>(ins)];
                state.regs[reg::<RD_MASK>(ins)] = rs1 ^ imm;
                state.ic = state.ic.wrapping_add(1);
            }
            Instruction::TOBEDECODED => {
                cache[state.ic] = instructions[state.ic]
                    .try_into()
                    .or(Err(EvalError::InvalidInstruction { offset: state.ic }))?;
            }
        };
    }

    Ok(state)
}

#[cfg(test)]
mod test {
    use crate::{
        encoding::{B_TYPE, I_TYPE, J_TYPE, R_TYPE, S_TYPE, U_TYPE},
        ISTYPE_MASK, ITYPE_IMM_MASK, RD_MASK, RS1_MASK, RS2_MASK, RTYPE_MASK, STYPE_HIGH_IMM_MASK,
        STYPE_LOW_IMM_MASK, UTYPE_IMM_MASK, UTYPE_MASK,
    };

    use super::sign_extend;
    use proptest::proptest;

    proptest! {
        #[test]
        fn test_sign_extend_positive(v in (0..127i8)) {
            let v2 = u32::try_from(v).unwrap();
            assert_eq!(sign_extend::<8>(v2), v2);
        }

        #[test]
        fn test_sign_extend_negative(v in (-128i8..-1)) {
            // encode the 2-complete in the u32
            let mut data = [0u8; 4];
            data[..1].copy_from_slice(&v.to_ne_bytes());
            let v2 = u32::from_ne_bytes(data);

            // re-encode the value as i32 and then u32
            let v3 = i32::from(v);
            let v3 = u32::from_ne_bytes(v3.to_ne_bytes());

            assert_eq!(sign_extend::<8>(v2), v3, "{v2:032b} {v3:032b}");
        }
    }

    #[test]
    fn test_sanity_check_encodings() {
        for (i, ins) in I_TYPE.iter().enumerate() {
            assert_eq!(
                ins & ISTYPE_MASK,
                *ins,
                "instruction at pos {i} has invalid encoding"
            );
        }
        for ins in U_TYPE {
            assert_eq!(ins & UTYPE_MASK, ins);
        }
        for ins in R_TYPE {
            assert_eq!(ins & RTYPE_MASK, ins);
        }
        for ins in J_TYPE {
            assert_eq!(ins & UTYPE_MASK, ins);
        }
        for ins in B_TYPE {
            assert_eq!(ins & ISTYPE_MASK, ins);
        }
        for ins in S_TYPE {
            assert_eq!(ins & ISTYPE_MASK, ins);
        }
    }

    #[test]
    fn test_masks_cover_all_bits() {
        assert_eq!(
            RS2_MASK | RS1_MASK | RD_MASK | RTYPE_MASK,
            u32::MAX,
            "R-Type masks should cover all bits [imm, rs1, funct3, rd, opcode]"
        );

        assert_eq!(
            ITYPE_IMM_MASK | RS1_MASK | RD_MASK | ISTYPE_MASK,
            u32::MAX,
            "I-Type masks should cover all bits [imm, rs1, funct3, rd, opcode]"
        );

        assert_eq!(
            STYPE_HIGH_IMM_MASK | RS2_MASK | RS1_MASK | STYPE_LOW_IMM_MASK | ISTYPE_MASK,
            u32::MAX,
            "S-Type masks should cover all bits [imm, rs1, funct3, rd, opcode]"
        );

        assert_eq!(
            UTYPE_IMM_MASK | RD_MASK | UTYPE_MASK,
            u32::MAX,
            "S-Type masks should cover all bits [imm, rs1, funct3, rd, opcode]"
        );
    }

    #[test]
    fn test_masks_dont_overlap() {
        let rtype_masks = [RS2_MASK, RS1_MASK, RD_MASK, RTYPE_MASK];
        for mask in rtype_masks {
            for other in rtype_masks.iter().filter(|m| **m != mask) {
                assert_eq!(mask & other, 0, "R-Type the masks bits should not overlap");
            }
        }

        let istype_masks = [ITYPE_IMM_MASK, RS1_MASK, RD_MASK, ISTYPE_MASK];
        for mask in istype_masks {
            for other in istype_masks.iter().filter(|m| **m != mask) {
                assert_eq!(mask & other, 0, "R-Type the masks bits should not overlap");
            }
        }

        let stype_masks = [
            STYPE_HIGH_IMM_MASK,
            RS2_MASK,
            RS1_MASK,
            STYPE_LOW_IMM_MASK,
            ISTYPE_MASK,
        ];
        for mask in stype_masks {
            for other in stype_masks.iter().filter(|m| **m != mask) {
                assert_eq!(mask & other, 0, "R-Type the masks bits should not overlap");
            }
        }

        let utype_masks = [UTYPE_IMM_MASK, RD_MASK, UTYPE_MASK];
        for mask in utype_masks {
            for other in utype_masks.iter().filter(|m| **m != mask) {
                assert_eq!(mask & other, 0, "R-Type the masks bits should not overlap");
            }
        }
    }
}
