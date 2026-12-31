//! Gfsk mode device configuration definitions

use super::common::*;

/// GFSK operating mode configuration
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct GfskChannel {
    /// Operating frequency
    pub freq: u32,
    /// Bitrate bandwidth
    pub br_bw: GfskBleBitrateBandwidth,
    /// Modulation index
    pub mi: GfskBleModIndex,
    /// Modulation shaping
    pub ms: ModShaping,
}

impl Default for GfskChannel {
    fn default() -> Self {
        Self {
            freq: 2_440_000_000,
            br_bw: GfskBleBitrateBandwidth::BR_0_250_BW_0_3,
            mi: GfskBleModIndex::MOD_IND_0_35,
            ms: ModShaping::Off,
        }
    }
}

/// Default GFSK sync word, chosen to be distinct from the `0x55` / `0xAA` preamble pattern
pub const GFSK_DEFAULT_SYNC_WORD: [u8; 5] = [0xD3, 0x91, 0xDA, 0x26, 0x8E];

#[cfg(feature = "serde")]
fn default_sync_word() -> [u8; 5] {
    GFSK_DEFAULT_SYNC_WORD
}

/// GFSK packet configuration
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct GfskConfig {
    /// Preamble length
    pub preamble_length: PreambleLength,
    /// Sync word length
    pub sync_word_length: GfskSyncWordLength,
    /// Sync words to match
    pub sync_word_match: SyncWordRxMatch,
    /// Sync word value, MSB first.
    ///
    /// Written to the sync word slot used for transmit by `sync_word_match`
    /// (2 or 3 when only that slot is selected, otherwise 1). Further slots
    /// can be set with [`Sx128x::set_syncword`](crate::Sx128x::set_syncword).
    ///
    /// The device reset value is `0x55` for every byte, which the receiver
    /// cannot tell apart from the preamble, so this must always be written.
    #[cfg_attr(feature = "serde", serde(default = "default_sync_word"))]
    pub sync_word: [u8; 5],
    /// Header type (implicit or explicit)
    pub header_type: GfskFlrcPacketLength,
    /// Payload length
    pub payload_length: u8,
    /// CRC mode
    pub crc_mode: GfskFlrcCrcModes,
    /// Packet whitening
    pub whitening: WhiteningModes,
}

impl Default for GfskConfig {
    fn default() -> Self {
        Self {
            preamble_length: PreambleLength::PreambleLength32,
            sync_word_length: GfskSyncWordLength::GFSK_SYNCWORD_LENGTH_5_BYTE,
            sync_word_match: SyncWordRxMatch::RADIO_RX_MATCH_SYNCWORD_1,
            sync_word: GFSK_DEFAULT_SYNC_WORD,
            header_type: GfskFlrcPacketLength::Variable,
            payload_length: 255,
            crc_mode: GfskFlrcCrcModes::RADIO_CRC_OFF,
            whitening: WhiteningModes::RADIO_WHITENING_OFF,
        }
    }
}

/// GFSK sync word length configuration
#[derive(Copy, Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum GfskSyncWordLength {
    /// Sync word length: 1 byte
    GFSK_SYNCWORD_LENGTH_1_BYTE = 0x00,
    /// Sync word length: 2 bytes
    GFSK_SYNCWORD_LENGTH_2_BYTE = 0x02,
    /// Sync word length: 3 bytes
    GFSK_SYNCWORD_LENGTH_3_BYTE = 0x04,
    /// Sync word length: 4 bytes
    GFSK_SYNCWORD_LENGTH_4_BYTE = 0x06,
    /// Sync word length: 5 bytes
    GFSK_SYNCWORD_LENGTH_5_BYTE = 0x08,
}
