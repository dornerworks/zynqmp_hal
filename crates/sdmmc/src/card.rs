//
// Copyright 2026, DornerWorks
//
// SPDX-License-Identifier: BSD-2-Clause
//

use tock_registers::{register_bitfields, LocalRegisterCopy};

use crate::SECTOR_SIZE;

/// CMD8 VHS value for 2.7-3.6 V ([SD-PHY] Table 4-18)
const VHS_2V7_3V6: u32 = 0b0001;

register_bitfields! {
    u16,
    /// [SD-PHY] 5.4, RCA register
    pub rca [
        RCA OFFSET(0) NUMBITS(16) [],
    ],
    /// [SD-PHY] 5.5, DSR register
    pub dsr [
        DSR OFFSET(0) NUMBITS(16) [],
    ],
}

register_bitfields! {
    u32,
    /// [SD-PHY] 5.1, Table 5-1
    pub ocr [
        POWER_UP_STATUS   OFFSET(31) NUMBITS(1) [],
        CCS               OFFSET(30) NUMBITS(1) [],
        UHSII_CARD_STATUS OFFSET(29) NUMBITS(1) [],
        CO2T              OFFSET(27) NUMBITS(1) [],
        S18A              OFFSET(24) NUMBITS(1) [],
        VDD_3V5_3V6       OFFSET(23) NUMBITS(1) [],
        VDD_3V4_3V5       OFFSET(22) NUMBITS(1) [],
        VDD_3V3_3V4       OFFSET(21) NUMBITS(1) [],
        VDD_3V2_3V3       OFFSET(20) NUMBITS(1) [],
        VDD_3V1_3V2       OFFSET(19) NUMBITS(1) [],
        VDD_3V0_3V1       OFFSET(18) NUMBITS(1) [],
        VDD_2V9_3V0       OFFSET(17) NUMBITS(1) [],
        VDD_2V8_2V9       OFFSET(16) NUMBITS(1) [],
        VDD_2V7_2V8       OFFSET(15) NUMBITS(1) [],
    ],
}

register_bitfields! {
    u64,
    /// [SD-PHY] 5.6, Table 5-17
    pub scr [
        SCR_STRUCTURE         OFFSET(60) NUMBITS(4) [],
        SD_SPEC               OFFSET(56) NUMBITS(4) [],
        DATA_STAT_AFTER_ERASE OFFSET(55) NUMBITS(1) [],
        SD_SECURITY           OFFSET(52) NUMBITS(3) [],
        SD_BUS_WIDTHS         OFFSET(48) NUMBITS(4) [],
        SD_SPEC3              OFFSET(47) NUMBITS(1) [],
        EX_SECURITY           OFFSET(43) NUMBITS(4) [],
        SD_SPEC4              OFFSET(42) NUMBITS(1) [],
        SD_SPECX              OFFSET(38) NUMBITS(4) [],
        /// [SD-PHY] Table 5-23
        CMD_SUPPORT           OFFSET(32) NUMBITS(5) [],
    ],
}

register_bitfields! {
    u128,
    /// [SD-PHY] 5.2, Table 5-2
    pub cid [
        MID OFFSET(120) NUMBITS(8)  [],
        OID OFFSET(104) NUMBITS(16) [],
        PNM OFFSET(64)  NUMBITS(40) [],
        PRV OFFSET(56)  NUMBITS(8)  [],
        PSN OFFSET(24)  NUMBITS(32) [],
        MDT OFFSET(8)   NUMBITS(12) [],
        CRC OFFSET(1)   NUMBITS(7)  [],  
    ],
    /// [SD-PHY] 5.3, Tables 5-4, 5-16 and 5.3.4-1
    pub csd [
        CSD_STRUCTURE      OFFSET(126) NUMBITS(2) [
            V1 = 0,
            V2 = 1,
            V3 = 2,
        ],
        TAAC               OFFSET(112) NUMBITS(8)  [],
        NSAC               OFFSET(104) NUMBITS(8)  [],
        TRAN_SPEED         OFFSET(96)  NUMBITS(8)  [],
        CCC                OFFSET(84)  NUMBITS(12) [],
        READ_BL_LEN        OFFSET(80)  NUMBITS(4)  [],
        READ_BLK_PARTIAL   OFFSET(79)  NUMBITS(1)  [],
        WRITE_BLK_MISALIGN OFFSET(78)  NUMBITS(1)  [],
        READ_BLK_MISALIGN  OFFSET(77)  NUMBITS(1)  [],
        DSR_IMP            OFFSET(76)  NUMBITS(1)  [],
        C_SIZE_V1          OFFSET(62)  NUMBITS(12) [],
        VDD_R_CURR_MIN     OFFSET(59)  NUMBITS(3)  [],
        VDD_R_CURR_MAX     OFFSET(56)  NUMBITS(3)  [],
        VDD_W_CURR_MIN     OFFSET(53)  NUMBITS(3)  [],
        VDD_W_CURR_MAX     OFFSET(50)  NUMBITS(3)  [],
        C_SIZE_MULT        OFFSET(47)  NUMBITS(3)  [],
        C_SIZE_V2          OFFSET(48)  NUMBITS(22) [],
        C_SIZE_V3          OFFSET(48)  NUMBITS(28) [],
        ERASE_BLK_EN       OFFSET(46)  NUMBITS(1)  [],
        SECTOR_SIZE        OFFSET(39)  NUMBITS(7)  [],
        WP_GRP_SIZE        OFFSET(32)  NUMBITS(7)  [],
        WP_GRP_ENABLE      OFFSET(31)  NUMBITS(1)  [],
        R2W_FACTOR         OFFSET(26)  NUMBITS(3)  [],
        WRITE_BL_LEN       OFFSET(22)  NUMBITS(4)  [],
        WRITE_BL_PARTIAL   OFFSET(21)  NUMBITS(1)  [],
        FILE_FORMAT_GRP    OFFSET(15)  NUMBITS(1)  [],
        COPY               OFFSET(14)  NUMBITS(1)  [],
        PERM_WRITE_PROTECT OFFSET(13)  NUMBITS(1)  [],
        TMP_WRITE_PROTECT  OFFSET(12)  NUMBITS(1)  [],
        FILE_FORMAT        OFFSET(10)  NUMBITS(2)  [],
        WP_UPC             OFFSET(9)   NUMBITS(1)  [],
        CRC                OFFSET(1)   NUMBITS(7)  [],
    ],
}

pub type Rca = LocalRegisterCopy<u16, rca::Register>;
pub type Dsr = LocalRegisterCopy<u16, dsr::Register>;
pub type Scr = LocalRegisterCopy<u64, scr::Register>;
pub type Cid = LocalRegisterCopy<u128, cid::Register>;

#[derive(Debug, Copy, Clone)]
pub struct Ocr {
    pub reg: LocalRegisterCopy<u32, ocr::Register>,
}

impl Ocr {
    pub fn new(value: u32) -> Self {
        Self {
            reg: LocalRegisterCopy::new(value),
        }
    }

    pub fn is_powered_up(&self) -> bool {
        self.reg.is_set(ocr::POWER_UP_STATUS)
    }

    pub fn is_high_capacity(&self) -> bool {
        self.reg.is_set(ocr::CCS)
    }

    pub fn supports_3v3(&self) -> bool {
        self.reg.is_set(ocr::VDD_3V2_3V3) || self.reg.is_set(ocr::VDD_3V3_3V4)
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Csd {
    pub reg: LocalRegisterCopy<u128, csd::Register>,
}

impl Csd {
    pub fn new(words: [u32; 4]) -> Self {
        let raw = words.iter().fold(0u128, |acc, &word| (acc << 32) | u128::from(word));
        Self {
            reg: LocalRegisterCopy::new(raw),
        }
    }

    pub fn structure(&self) -> u8 {
        self.reg.read(csd::CSD_STRUCTURE) as u8
    }

    /// [SD-PHY] 5.3.2, 5.3.3 and 5.3.4
    pub fn capacity(&self) -> Option<u64> {
        use csd::CSD_STRUCTURE::Value;

        let cap = match self.reg.read_as_enum(csd::CSD_STRUCTURE)? {
            Value::V1 => {
                let c_size = self.reg.read(csd::C_SIZE_V1);
                let shift = self.reg.read(csd::C_SIZE_MULT) + 2 + self.reg.read(csd::READ_BL_LEN);
                (c_size + 1) << shift
            },
            Value::V2 => {
                (self.reg.read(csd::C_SIZE_V2) + 1) * 512 * 1024
            },
            Value::V3 => {
                (self.reg.read(csd::C_SIZE_V3) + 1) * 512 * 1024
            },
        };
        Some(cap as u64)
    }
}

/// [SD-PHY] 4.9, Responses
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ResponseType {
    None,
    R1,
    R1b,
    R2,
    R3,
    R6,
    R7,
}

/// [SD-PHY] 4.7.4, Detailed Command Description
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Command {
    /// CMD0: Reset to idle state
    CMD0_GO_IDLE_STATE,
    /// CMD2: Ask every card to send its CID
    CMD2_ALL_SEND_CID,
    /// CMD3: Ask the card to publish a new RCA
    CMD3_SEND_RELATIVE_ADDR,
    /// CMD7: Select the card, which moves it to the transfer state
    CMD7_SELECT_DESELECT_CARD { rca: u16 },
    /// CMD8: Send interface condition, the card echoes `check_pattern` ([SD-PHY] 4.3.13)
    CMD8_SEND_IF_COND { check_pattern: u8 },
    /// CMD9: Send the CSD register
    CMD9_SEND_CSD { rca: u16 },
    /// CMD12: Stop a multi-block transfer
    CMD12_STOP_TRANSMISSION,
    /// CMD16: Set the block length in bytes (SDSC only)
    CMD16_SET_BLOCKLEN { len: u32 },
    /// CMD17: Read one block
    CMD17_READ_SINGLE_BLOCK { address: u32 },
    /// CMD18: Read blocks until stopped
    CMD18_READ_MULTIPLE_BLOCK { address: u32 },
    /// CMD24: Write one block
    CMD24_WRITE_BLOCK { address: u32 },
    /// CMD25: Write blocks until stopped
    CMD25_WRITE_MULTIPLE_BLOCK { address: u32 },
    /// CMD55: The next command is an application command
    CMD55_APP_CMD { rca: u16 },
    /// ACMD6: Set the data bus width in bits
    ACMD6_SET_BUS_WIDTH { width: u8 },
    /// ACMD41: Start initialization and read the OCR ([SD-PHY] 4.2.3.1)
    ACMD41_SD_SEND_OP_COND,
    /// ACMD41: With a zero voltage window ([SD-PHY] 4.2.3.1)
    ACMD41_SD_SEND_OP_COND_INQUIRY,
}

impl Command {
    pub const fn index(&self) -> u8 {
        match self {
            Self::CMD0_GO_IDLE_STATE => 0,
            Self::CMD2_ALL_SEND_CID => 2,
            Self::CMD3_SEND_RELATIVE_ADDR => 3,
            Self::ACMD6_SET_BUS_WIDTH { .. } => 6,
            Self::CMD7_SELECT_DESELECT_CARD { .. } => 7,
            Self::CMD8_SEND_IF_COND { .. } => 8,
            Self::CMD9_SEND_CSD {.. } => 9,
            Self::CMD12_STOP_TRANSMISSION => 12,
            Self::CMD16_SET_BLOCKLEN { .. } => 16,
            Self::CMD17_READ_SINGLE_BLOCK { .. } => 17,
            Self::CMD18_READ_MULTIPLE_BLOCK { .. } => 18,
            Self::CMD24_WRITE_BLOCK { .. } => 24,
            Self::CMD25_WRITE_MULTIPLE_BLOCK { .. } => 25,
            Self::ACMD41_SD_SEND_OP_COND | Self::ACMD41_SD_SEND_OP_COND_INQUIRY => 41,
            Self::CMD55_APP_CMD { .. } => 55,
        }
    }

    pub const fn arg(&self) -> u32 {
        match *self {
            Self::CMD0_GO_IDLE_STATE 
            | Self::CMD2_ALL_SEND_CID 
            | Self::CMD3_SEND_RELATIVE_ADDR
            | Self::CMD12_STOP_TRANSMISSION
            | Self::ACMD41_SD_SEND_OP_COND_INQUIRY => {
                0
            },
            Self::CMD7_SELECT_DESELECT_CARD { rca } 
            | Self::CMD9_SEND_CSD { rca }
            | Self::CMD55_APP_CMD { rca } => {
                (rca as u32) << 16
            },
            Self::CMD8_SEND_IF_COND { check_pattern } => {
                (VHS_2V7_3V6 << 8) | check_pattern as u32
            },
            Self::CMD16_SET_BLOCKLEN { len } => {
                len
            },
            Self::CMD17_READ_SINGLE_BLOCK { address } 
            | Self::CMD18_READ_MULTIPLE_BLOCK { address }
            | Self::CMD24_WRITE_BLOCK { address }
            | Self::CMD25_WRITE_MULTIPLE_BLOCK { address } => {
                address
            },
            Self::ACMD6_SET_BUS_WIDTH { width } => {
                match width {
                    1 => 0b00,
                    4 => 0b10,
                    _ => panic!("SD bus width must be 1 or 4"),
                }
            },
            Self::ACMD41_SD_SEND_OP_COND => {
                ocr::CCS::SET.value | ocr::VDD_3V2_3V3::SET.value | ocr::VDD_3V3_3V4::SET.value
            }
        }
    }

    pub const fn response(&self) -> ResponseType {
        match self {
            Self::CMD0_GO_IDLE_STATE => ResponseType::None,
            Self::CMD2_ALL_SEND_CID
            | Self::CMD9_SEND_CSD { .. } => ResponseType::R2,
            Self::CMD3_SEND_RELATIVE_ADDR => ResponseType::R6,
            Self::CMD7_SELECT_DESELECT_CARD { .. }
            | Self::CMD12_STOP_TRANSMISSION => ResponseType::R1b,
            Self::CMD8_SEND_IF_COND { .. } => ResponseType::R7,
            Self::ACMD41_SD_SEND_OP_COND | Self::ACMD41_SD_SEND_OP_COND_INQUIRY => ResponseType::R3,
            Self::CMD16_SET_BLOCKLEN { .. }
            | Self::CMD17_READ_SINGLE_BLOCK { .. }
            | Self::CMD18_READ_MULTIPLE_BLOCK { .. }
            | Self::CMD24_WRITE_BLOCK { .. }
            | Self::CMD25_WRITE_MULTIPLE_BLOCK { .. }
            | Self::CMD55_APP_CMD { .. }
            | Self::ACMD6_SET_BUS_WIDTH { .. } => ResponseType::R1,
        }
    }

    pub const fn is_app(&self) -> bool {
        matches!(
            self, 
            Self::ACMD6_SET_BUS_WIDTH { .. } | Self::ACMD41_SD_SEND_OP_COND | Self::ACMD41_SD_SEND_OP_COND_INQUIRY
        )
    }

    pub const fn is_read(&self) -> bool {
        matches!(
            self,
            Self::CMD17_READ_SINGLE_BLOCK { .. } | Self::CMD18_READ_MULTIPLE_BLOCK { .. }
        )
    }

    pub const fn is_write(&self) -> bool {
        matches!(
            self,
            Self::CMD24_WRITE_BLOCK { .. } | Self::CMD25_WRITE_MULTIPLE_BLOCK { .. }
        )
    }

    pub const fn is_multi_block(&self) -> bool {
        matches!(
            self,
            Self::CMD18_READ_MULTIPLE_BLOCK { .. } | Self::CMD25_WRITE_MULTIPLE_BLOCK { .. }
        )
    }

    pub const fn has_data(&self) -> bool {
        self.is_read() || self.is_write()
    }

    pub const fn uses_dat_line(&self) -> bool {
        self.has_data() || matches!(self.response(), ResponseType::R1b)
    }

    /// [SD-PHY] 4.3.14, Command Functional Difference in Card Capacity Types
    pub fn block_address(sector: u64, is_high_capacity: bool) -> Option<u32> {
        let address = if is_high_capacity {
            sector
        } else {
            sector.checked_mul(SECTOR_SIZE as u64)?
        };
        u32::try_from(address).ok()
    }
}

/// R1: Card status ([SD-PHY] 4.10.1, Table 4-42)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct CardStatus {
    pub value: u32,
}

impl CardStatus {
    pub const ERROR_MASK: u32 = 0xFDF9_8008;
    pub const APP_CMD_MASK: u32 = 1 << 5;

    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    pub fn errors(&self) -> u32 {
        self.value & Self::ERROR_MASK
    }

    pub fn app_cmd(&self) -> bool {
        self.value & Self::APP_CMD_MASK != 0
    }
}

/// R6: Published RCA ([SD-PHY] 4.9.5)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PublishedRca {
    pub value: u32,
}

impl PublishedRca {
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    pub fn rca(self) -> u16 {
        (self.value >> 16) as u16
    }
}

/// R7: Card interface condition ([SD-PHY] 4.9.6)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IfCond {
    pub value: u32,
}

impl IfCond {
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    pub fn accepted(self, check_pattern: u8) -> bool {
        (self.value >> 8) & 0xF == VHS_2V7_3V6 && self.value as u8 == check_pattern
    }
}
