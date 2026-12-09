//
// Copyright 2026, DornerWorks
//
// SPDX-License-Identifier: BSD-2-Clause
//

use core::marker::PhantomData;
use core::ops::Deref;

use tock_registers::fields::FieldValue;
use tock_registers::interfaces::{ReadWriteable, Readable, Writeable};
use tock_registers::LocalRegisterCopy;

use sdmmc::{Command, ResponseType, SECTOR_SIZE};
use zynqmp_pac::sdhci::*;

const POLL_LIMIT: u32 = 1_000_000;
/// [SD-HOST] 2.2.34, Table 2-46
const SPEC_VERSION_3_00: u8 = 2;
/// [SD-HOST] 2.2.15, Table 2-21
const DATA_TIMEOUT_MAX: u8 = 0xE;
/// [SD-HOST] 2.2.2, Block Size Register
const SDMA_BOUNDARY_SELECT: block_size::HOST_SDMA_BUFFER_BOUNDARY::Value = block_size::HOST_SDMA_BUFFER_BOUNDARY::Value::Size512K;
const SDMA_BOUNDARY: u32 = 4096 << SDMA_BOUNDARY_SELECT as u32;
/// [SD-HOST] 2.2.14, Table 2-20
const MAX_CLOCK_DIVIDER: u32 = 0x3FF;
/// [UG1085] Chapter 26, DLL Clock Mode
pub const MIN_BASE_CLOCK_HZ: u32 = 200_000_000;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum HostError {
    ResetTimeout,
    UnsupportedVersion(u8),
    NoSdma,
    No3v3,
    ClockStableTimeout,
    ClockOutOfRange,
    InhibitTimeout,
    LineResetTimeout,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ErrorFlags {
    pub bits: u16,
}

impl ErrorFlags {
    pub fn command_timeout(self) -> bool {
        self.bits & error_interrupt::COMMAND_TIMEOUT_ERROR::SET.value != 0
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Events {
    pub command_complete: bool,
    pub transfer_complete: bool,
    pub dma_boundary: bool,
    pub error: Option<ErrorFlags>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DataTransfer {
    pub phys_addr: u32,
    pub blocks: u16,
}

/// [SD-HOST] 2.2.25, Table 2-33
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Capabilities {
    base_clock_mhz: Option<u8>,
    sdma: bool,
    voltage_3v3: bool,
}

impl Capabilities {
    fn from_raw(lo: u32) -> Self {
        let lo = LocalRegisterCopy::<u32, capabilities_lo::Register>::new(lo);
        let base_clock_mhz = match lo.read(capabilities_lo::BASE_CLOCK_FREQUENCY_FOR_SD_CLOCK) {
            0 => None,
            mhz => Some(mhz as u8),
        };
        Self {
            base_clock_mhz,
            sdma: lo.is_set(capabilities_lo::SDMA_SUPPORT),
            voltage_3v3: lo.is_set(capabilities_lo::VOLTAGE_SUPPORT_3V3),
        }
    }
}

pub struct Reset;
pub struct Ready;

pub struct Device<S> {
    ptr: *mut RegisterBlock,
    phantom: PhantomData<S>,
}

impl<S> Device<S> {
    fn capabilities(&self) -> Capabilities {
        Capabilities::from_raw(self.capabilities_lo.get())
    }
}

impl<S> Deref for Device<S> {
    type Target = RegisterBlock;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.ptr }
    }
}

impl Device<Reset> {
    pub unsafe fn new(ptr: *mut RegisterBlock) -> Self {
        Self {
            ptr,
            phantom: PhantomData,
        }
    }

    /// [UG1085] Table 332, SD Configuration
    pub fn init(self) -> Result<Device<Ready>, HostError> {
        self.reset_all()?;

        let version = self.host_controller_version.read(host_controller_version::SPECIFICATION_VERSION_NUMBER) as u8;
        if version < SPEC_VERSION_3_00 {
            return Err(HostError::UnsupportedVersion(version));
        }

        let caps = self.capabilities();
        if !caps.sdma {
            return Err(HostError::NoSdma);
        }
        if !caps.voltage_3v3 {
            return Err(HostError::No3v3);
        }

        self.set_defaults();

        Ok(Device {
            ptr: self.ptr,
            phantom: PhantomData,
        })
    }

    /// [SD-HOST] 2.2.16, Software Reset Register
    fn reset_all(&self) -> Result<(), HostError> {
        self.software_reset.write(software_reset::SOFTWARE_RESET_ALL::SET);
        for _ in 0..POLL_LIMIT {
            if !self.software_reset.is_set(software_reset::SOFTWARE_RESET_ALL)
            {
                return Ok(());
            }
        }
        Err(HostError::ResetTimeout)
    }

    /// [SD-HOST] 3.5, Timeout Setting on DAT Line, and 1.8, Relationship between Interrupt Control Registers
    fn set_defaults(&self) {
        self.clock_control.set(0);
        self.power_control.set(0);
        self.host_control1.set(0);
        self.host_control2.set(0);

        self.timeout_control.write(timeout_control::DATA_TIMEOUT_COUNTER_VALUE.val(DATA_TIMEOUT_MAX));

        self.normal_interrupt_status_enable.write(
            normal_interrupt::COMMAND_COMPLETE::SET
                + normal_interrupt::TRANSFER_COMPLETE::SET
                + normal_interrupt::DMA_INTERRUPT::SET,
        );
        self.error_interrupt_status_enable.write(
            error_interrupt::COMMAND_TIMEOUT_ERROR::SET
                + error_interrupt::COMMAND_CRC_ERROR::SET
                + error_interrupt::COMMAND_END_BIT_ERROR::SET
                + error_interrupt::COMMAND_INDEX_ERROR::SET
                + error_interrupt::DATA_TIMEOUT_ERROR::SET
                + error_interrupt::DATA_CRC_ERROR::SET
                + error_interrupt::DATA_END_BIT_ERROR::SET
                + error_interrupt::CURRENT_LIMIT_ERROR::SET
                + error_interrupt::AUTO_CMD12_ERROR::SET
                + error_interrupt::ADMA_ERROR::SET,
        );
        self.normal_interrupt_signal_enable.set(0);
        self.error_interrupt_signal_enable.set(0);

        self.error_interrupt_status.set(u16::MAX);
        self.normal_interrupt_status.set(u16::MAX);
    }
}

impl Device<Ready> {
    pub fn base_clock_hz(&self) -> u32 {
        self.capabilities()
            .base_clock_mhz
            .map_or(0, |mhz| u32::from(mhz) * 1_000_000)
            .max(MIN_BASE_CLOCK_HZ)
    }

    /// [SD-HOST] 3.3, SD Bus Power Control
    pub fn power_on_3v3(&self) {
        self.power_control.write(power_control::SD_BUS_VOLTAGE_SELECT::V3_3);
        self.power_control.write(power_control::SD_BUS_VOLTAGE_SELECT::V3_3 + power_control::SD_BUS_POWER::SET);
    }

    /// [SD-HOST] 3.2.3, SD Clock Frequency Change Sequence, and [UG1085] Table 333
    pub fn set_clock(&self, base_hz: u32, target_hz: u32) -> Result<u32, HostError> {
        let (divider, actual) = clock_divider(base_hz, target_hz).ok_or(HostError::ClockOutOfRange)?;

        self.clock_control.set(0);
        self.clock_control.write(
            clock_control::SDCLK_FREQUENCY_SELECT.val(divider & 0xFF)
                + clock_control::SDCLK_FREQUENCY_SELECT_UPPER.val(divider >> 8)
                + clock_control::CLOCK_GENERATOR_SELECT::Divided
                + clock_control::INTERNAL_CLOCK_ENABLE::SET,
        );

        let stable = (0..POLL_LIMIT).any(|_| {
            self.clock_control.is_set(clock_control::INTERNAL_CLOCK_STABLE)
        });
        if !stable {
            return Err(HostError::ClockStableTimeout);
        }

        self.clock_control.modify(clock_control::SD_CLOCK_ENABLE::SET);
        
        Ok(actual)
    }

    /// [SD-HOST] 3.4, Changing Bus Width
    pub fn set_bus_width(&self, width: u8) {
        let width = match width {
            1 => host_control1::DATA_TRANSFER_WIDTH::OneBit,
            4 => host_control1::DATA_TRANSFER_WIDTH::FourBit,
            _ => panic!("SD bus width must be 1 or 4"),
        };
        self.host_control1.modify(width + host_control1::EXTENDED_DATA_TRANSFER_WIDTH::CLEAR);
    }

    /// [SD-HOST] 2.2.21 / 2.2.22, Interrupt Signal Enable Registers
    pub fn enable_signals(&self) {
        self.normal_interrupt_signal_enable.set(self.normal_interrupt_status_enable.get());
        self.error_interrupt_signal_enable.set(self.error_interrupt_status_enable.get());
    }

    /// [SD-HOST] 3.7.1.1 (issuing a command) and 3.7.2.2 (SDMA transfer)
    pub fn send_command(&self, cmd: Command, data: Option<DataTransfer>) -> Result<(), HostError> {
        self.wait_not_inhibited(cmd.uses_dat_line())?;

        match data {
            Some(xfer) => {
                self.sdma_system_address.set(xfer.phys_addr);
                self.block_size.write(
                    block_size::TRANSFER_BLOCK_SIZE.val(SECTOR_SIZE as u16)
                        + block_size::HOST_SDMA_BUFFER_BOUNDARY.val(SDMA_BOUNDARY_SELECT as u16),
                );
                self.block_count.set(xfer.blocks);
                self.transfer_mode.write(transfer_mode_value(cmd));
            },
            None => {
                self.transfer_mode.set(0)
            },
        }

        self.argument1.set(cmd.arg());
        self.command.write(command_value(cmd, data.is_some()));

        Ok(())
    }

    /// [SD-HOST] 2.2.17 / 2.2.18, Interrupt Status Registers
    pub fn collect_events(&self) -> Events {
        let errors = self.error_interrupt_status.get();
        if errors != 0 {
            self.error_interrupt_status.set(errors);
        }

        let normal = self.normal_interrupt_status.extract();
        let ack = normal.get() & !normal_interrupt::ERROR_INTERRUPT::SET.value;
        if ack != 0 {
            self.normal_interrupt_status.set(ack);
        }

        Events {
            command_complete: normal.is_set(normal_interrupt::COMMAND_COMPLETE),
            transfer_complete: normal.is_set(normal_interrupt::TRANSFER_COMPLETE),
            dma_boundary: normal.is_set(normal_interrupt::DMA_INTERRUPT),
            error: (errors != 0).then_some(ErrorFlags { bits: errors }),
        }
    }

    /// [SD-HOST] 3.7.2.2, Using SDMA, step (13)
    pub fn resume_sdma(&self, phys_addr: u32) {
        self.sdma_system_address.set(phys_addr);
    }

    /// [SD-HOST] 2.2.2, Block Size Register
    pub fn next_sdma_boundary(&self, phys_addr: u32) -> u32 {
        (phys_addr & !(SDMA_BOUNDARY - 1)).wrapping_add(SDMA_BOUNDARY)
    }

    /// [SD-HOST] 2.2.7, Table 2-12
    pub fn response(&self) -> u32 {
        self.response[0].get()
    }

    pub fn response_long(&self) -> [u32; 4] {
        realign_r136([
            self.response[0].get(),
            self.response[1].get(),
            self.response[2].get(),
            self.response[3].get(),
        ])
    }

    /// [SD-HOST] 3.10, Error Recovery
    pub fn reset_lines(&self) -> Result<(), HostError> {
        self.software_reset.write(
            software_reset::SOFTWARE_RESET_CMD_LINE::SET
                + software_reset::SOFTWARE_RESET_DAT_LINE::SET,
        );

        let cleared = (0..POLL_LIMIT).any(|_| {
            let reset = self.software_reset.extract();
            !reset.is_set(software_reset::SOFTWARE_RESET_CMD_LINE)
                && !reset.is_set(software_reset::SOFTWARE_RESET_DAT_LINE)
        });

        if cleared {
            Ok(())
        } else {
            Err(HostError::LineResetTimeout)
        }
    }

    /// [SD-HOST] 3.7.1.1, Issuing a command
    fn wait_not_inhibited(&self, uses_dat: bool) -> Result<(), HostError> {
        let free = (0..POLL_LIMIT).any(|_| {
            let state = self.present_state.extract();
            !state.is_set(present_state::COMMAND_INHIBIT_CMD)
                && !(uses_dat && state.is_set(present_state::COMMAND_INHIBIT_DAT))
        });

        if free {
            Ok(())
        } else {
            Err(HostError::InhibitTimeout)
        }
    }
}

/// [SD-HOST] 2.2.14, Clock Control Register.
fn clock_divider(base_hz: u32, target_hz: u32) -> Option<(u16, u32)> {
    if target_hz == 0 {
        return None;
    }
    if base_hz <= target_hz {
        return Some((0, base_hz));
    }
    let divider = base_hz.div_ceil(2 * target_hz);
    if divider > MAX_CLOCK_DIVIDER {
        return None;
    }
    Some((divider as u16, base_hz / (2 * divider)))
}

/// [SD-HOST] 2.2.6, Tables 2-9 and 2-10
fn command_value(cmd: Command, data: bool) -> FieldValue<u16, command::Register> {
    use command::*;

    let response = match cmd.response() {
        ResponseType::None => {
            RESPONSE_TYPE_SELECT::NoResponse
        },
        ResponseType::R2 => {
            RESPONSE_TYPE_SELECT::Length136 + COMMAND_CRC_CHECK_ENABLE::SET
        },
        ResponseType::R3 => RESPONSE_TYPE_SELECT::Length48,
        ResponseType::R1 | ResponseType::R6 | ResponseType::R7 => {
            RESPONSE_TYPE_SELECT::Length48
                + COMMAND_CRC_CHECK_ENABLE::SET
                + COMMAND_INDEX_CHECK_ENABLE::SET
        },
        ResponseType::R1b => {
            RESPONSE_TYPE_SELECT::Length48CheckBusy
                + COMMAND_CRC_CHECK_ENABLE::SET
                + COMMAND_INDEX_CHECK_ENABLE::SET
        },
    };

    let data = if data {
        DATA_PRESENT_SELECT::SET
    } else {
        DATA_PRESENT_SELECT::CLEAR
    };

    COMMAND_INDEX.val(u16::from(cmd.index())) + COMMAND_TYPE::Normal + response + data
}

/// [SD-HOST] 2.2.5, Transfer Mode Register
fn transfer_mode_value(cmd: Command) -> FieldValue<u16, transfer_mode::Register> {
    use transfer_mode::*;

    let direction = if cmd.is_read() {
        DATA_TRANSFER_DIRECTION_SELECT::Read
    } else {
        DATA_TRANSFER_DIRECTION_SELECT::Write
    };
    let multi = if cmd.is_multi_block() {
        MULTI_SINGLE_BLOCK_SELECT::SET + AUTO_COMMAND_ENABLE::AutoCmd12
    } else {
        MULTI_SINGLE_BLOCK_SELECT::CLEAR + AUTO_COMMAND_ENABLE::Disabled
    };

    DMA_ENABLE::SET + BLOCK_COUNT_ENABLE::SET + direction + multi
}

/// [SD-HOST] 2.2.7, Table 2-12
fn realign_r136(regs: [u32; 4]) -> [u32; 4] {
    [
        (regs[3] << 8) | (regs[2] >> 24),
        (regs[2] << 8) | (regs[1] >> 24),
        (regs[1] << 8) | (regs[0] >> 24),
        regs[0] << 8,
    ]
}
