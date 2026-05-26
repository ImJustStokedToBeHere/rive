use std::fmt::Display;
use std::path::Path;

use strum::EnumCount;
use strum::IntoStaticStr;
use strum_macros::*;

use crate::bit;
use crate::engine::EngineMode;
use crate::engine::with_engine;

#[derive(Debug, Copy, Clone, Default, strum_macros::Display, IntoStaticStr, EnumCount)]
pub enum KeystrokeKinds {
    #[default]
    #[strum(to_string = "k")]
    UpKey = 0x6b,
    #[strum(to_string = "j")]
    DownKey = 0x6a,
    #[strum(to_string = "h")]
    LeftKey = 0x68,
    #[strum(to_string = "l")]
    RightKey = 0x6c,
    #[strum(to_string = "Arrow Up")]
    UpArrow = 0xF700,
    #[strum(to_string = "Arrow Left")]
    LeftArrow = 63234,
    #[strum(to_string = "Arrow Down")]
    DownArrow = 63233,
    #[strum(to_string = "Arrow Right")]
    RightArrow = 63235,
    #[strum(to_string = "Up Left Key")]
    UpleftKey = 0x79,
    #[strum(to_string = "Up Right Key")]
    UprightKey = 0x75,
    #[strum(to_string = "Down Left Key")]
    DownleftKey = 0x62,
    #[strum(to_string = "Down Right Key")]
    DownrightKey = 0x6e,
    #[strum(to_string = ">")]
    DescendKey = 0x3e,
    #[strum(to_string = "<")]
    AscendKey = 0x3c,
    #[strum(to_string = "z")]
    RestKey = 0x7a,
    #[strum(to_string = "Z")]
    AutoRestKey = 0x5a,
    #[strum(to_string = "s")]
    SearchKey = 0x73,
    #[strum(to_string = "i")]
    InventoryKey = 0x69,
    #[strum(to_string = " ")]
    AcknowledgeKey = 0x20,
    #[strum(to_string = "e")]
    EquipKey = 0x65,
    #[strum(to_string = "r")]
    UnequipKey = 0x72,
    #[strum(to_string = "a")]
    ApplyKey = 0x61,
    #[strum(to_string = "t")]
    ThrowKey = 0x74,
    #[strum(to_string = "T")]
    RethrowKey = 0x54,
    #[strum(to_string = "R")]
    RelabelKey = 0x52,
    #[strum(to_string = "w")]
    SwapKey = 0x77,
    #[strum(to_string = "\\")]
    TrueColorsKey = 0x5c,
    #[strum(to_string = "]")]
    StealthRangeKey = 0x5d,
    #[strum(to_string = "d")]
    DropKey = 0x64,
    #[strum(to_string = "c")]
    CallKey = 0x63,
    #[strum(to_string = "Q")]
    QuitKey = 0x51,
    #[strum(to_string = "M")]
    MessageArchiveKey = 0x4d,
    #[strum(to_string = "?")]
    BrogueHelpKey = 0x3f,
    #[strum(to_string = "D")]
    DiscoveriesKey = 0x44,
    #[strum(to_string = "F")]
    FeatsKey = 0x46,
    #[strum(to_string = "C")]
    CreateItemMonsterKey = 0x43,
    #[strum(to_string = "x")]
    ExploreKey = 0x78,
    #[strum(to_string = "A")]
    AutoplayKey = 0x41,
    #[strum(to_string = "~")]
    SeedKey = 0x7e,
    #[strum(to_string = "&")]
    EasyModeKey = 0x26,
    #[strum(to_string = "esc key")]
    EscapeKey = 0x1B,
    #[strum(to_string = "enter key")]
    ReturnKey = 0xA,
    #[strum(to_string = "del key")]
    DeleteKey = 0x7,
    #[strum(to_string = "tab key")]
    TabKey = 0x09,
    #[strum(to_string = "shift + tab key")]
    ShiftTabKey = 0x19, // Cocoa reports shift-tab this way for some reason.,
    #[strum(to_string = ".")]
    PeriodKey = 0x2e,
    #[strum(to_string = "V")]
    ViewRecordingKey = 0x56,
    #[strum(to_string = "O")]
    LoadSavedGameKey = 0x4f,
    #[strum(to_string = "S")]
    SaveGameKey = 0x53,
    #[strum(to_string = "N")]
    NewGameKey = 0x4e,
    #[strum(to_string = "G")]
    GraphicsKey = 0x47,
    #[strum(to_string = "P")]
    SwitchToPlayingKey = 0x50,
    #[strum(to_string = "Num 0")]
    Numpad0 = 0x30,
    #[strum(to_string = "Num 1")]
    Numpad1 = 0x31,
    #[strum(to_string = "Num 2")]
    Numpad2 = 0x32,
    #[strum(to_string = "Num 3")]
    Numpad3 = 0x33,
    #[strum(to_string = "Num 4")]
    Numpad4 = 0x34,
    #[strum(to_string = "Num 5")]
    Numpad5 = 0x35,
    #[strum(to_string = "Num 6")]
    Numpad6 = 0x36,
    #[strum(to_string = "Num 7")]
    Numpad7 = 0x37,
    #[strum(to_string = "Num 8")]
    Numpad8 = 0x38,
    #[strum(to_string = "Num 9")]
    Numpad9 = 0x39,
    #[strum(to_string = "PgUp")]
    PageUpKey = 0xF72C,
    #[strum(to_string = "PgDn")]
    PageDownKey = 0xF72D,
    #[strum(to_string = "Prnt Screen")]
    PrintscreenKey = 0x2C,
    #[strum(to_string = "Unk Key")]
    UnknownKey = (128 + 19)
}

impl KeystrokeKinds {
    pub const KEYSTROKE_TABLE: [u64; 18] = [KeystrokeKinds::UpArrow as u64,
                                            KeystrokeKinds::LeftArrow as u64,
                                            KeystrokeKinds::DownArrow as u64,
                                            KeystrokeKinds::RightArrow as u64,
                                            KeystrokeKinds::EscapeKey as u64,
                                            KeystrokeKinds::ReturnKey as u64,
                                            KeystrokeKinds::DeleteKey as u64,
                                            KeystrokeKinds::TabKey as u64,
                                            KeystrokeKinds::Numpad0 as u64,
                                            KeystrokeKinds::Numpad1 as u64,
                                            KeystrokeKinds::Numpad2 as u64,
                                            KeystrokeKinds::Numpad3 as u64,
                                            KeystrokeKinds::Numpad4 as u64,
                                            KeystrokeKinds::Numpad5 as u64,
                                            KeystrokeKinds::Numpad6 as u64,
                                            KeystrokeKinds::Numpad7 as u64,
                                            KeystrokeKinds::Numpad8 as u64,
                                            KeystrokeKinds::Numpad9 as u64];

    pub fn char_spelling(&self) -> Option<char> {
        let int_val = *self as u32;
        char::from_u32(int_val)
    }

    pub fn spelling(&self) -> &'static str {
        self.into()
    }
}

pub enum SeekModes {
    Turn,
    Depth
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, EnumCount, IntoStaticStr)]
pub enum EventType {
    #[strum(to_string = "Keystroke")]
    Keystroke,
    #[strum(to_string = "Left Mouse Up")]
    LeftMouseUp,
    #[strum(to_string = "Left Mouse Down")]
    LeftMouseDown,
    #[strum(to_string = "Right Mouse Down")]
    RightMouseDown,
    #[strum(to_string = "Right Mouse Down")]
    RightMouseUp,
    #[strum(to_string = "Mouse Entered Cell")]
    MouseEnteredCell,
    #[strum(to_string = "Rng Check")]
    RngCheck,
    #[strum(to_string = "Save Game Loaded")]
    SaveGameLoaded,
    #[strum(to_string = "End Recording")]
    EndRecording,
    #[strum(to_string = "Event Error")]
    EventErr
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrTy {
    RecordingLocOutOfBounds
}

impl Display for ErrTy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            ErrTy::RecordingLocOutOfBounds => "RecordingBuffer.RecordingLocation out of bounds"
        })
    }
}

#[derive(Debug, Clone)]
pub struct Error {
    msg: String,
    ty: ErrTy
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} - {}", self.ty, self.msg)
    }
}

// events are recorded like so --
// Keystroke: EventType, keystroke value, modifier flags - 3 bytes
// Everything else: EventType, x coord, y coord, modifier flags - 4 bytes
// this should be sanitized because user created games can possibly contain more than a byte per
// parameter
pub struct Event {
    ty: EventType,
    params: (i64, i64),
    control_key: bool,
    shift_key: bool
}
// #define INPUT_RECORD_BUFFER     1000        // the threshold size before flushing the record buffer to disk
// #define INPUT_RECORD_BUFFER_MAX_SIZE 1100   // the maximum size of the record buffer
// #define DEFAULT_PLAYBACK_DELAY  50
pub struct Recorder {
    recording_loc: usize,
    playback_lock: usize,
    inp_buf: Vec<u8>
}

impl Recorder {
    const INP_BUFFER_FLUSH_THRESHOLD: usize = 1000;
    const INP_BUFFER_MAX_SIZE: usize = 1100;
    const RECORDING_HEADER_LEN: usize = 36;

    pub fn new() -> Self {
        Self { recording_loc: 0,
               playback_lock: 0,
               inp_buf: Vec::new() }
    }

    pub fn record_char(&mut self, c: u8) -> Result<bool, Error> {
        if self.recording_loc < Self::INP_BUFFER_MAX_SIZE {
            self.inp_buf[self.recording_loc] = c;
            self.recording_loc += 1;
            Ok(true)
        } else {
            println!("recording buffer len exceeeded at {}, turn number {}",
                     self.recording_loc - 1,
                     with_engine(|engine| engine.player.borrow().turn_num));

            Err(Error { ty: ErrTy::RecordingLocOutOfBounds,
                        msg: format!("recording buffer len exceeeded at {}, turn number {}",
                                     self.recording_loc - 1,
                                     with_engine(|engine| engine.player.borrow().turn_num)) })
        }
    }

    pub fn is_ready_to_flush_to_disk(&self) -> bool {
        self.recording_loc >= Self::INP_BUFFER_FLUSH_THRESHOLD
    }

    fn encode_num_as_bytes(mut num: u64, byte_len: usize, inp_buf: &mut [u8]) -> Result<bool, Error> {
        let mut idx = byte_len as i16 - 1;

        while idx >= 0 {
            inp_buf[idx as usize] = (num % 256) as u8;
            num /= 256;
            idx -= 1;
        }

        Ok(true)
    }

    pub fn record_num(&mut self, num: u64, byte_len: usize) -> Result<bool, Error> {
        assert!(byte_len <= 10, "we don't want to record a more than 10 digit number");

        let mut byte_buf: [u8; 10] = [0; 10];
        Self::encode_num_as_bytes(num, byte_len, &mut byte_buf)?;

        let mut recorded = false;

        for c in byte_buf {
            recorded = self.record_char(c)?;
        }

        Ok(recorded)
    }

    pub fn record_event(&mut self, event: &Event) -> Result<bool, Error> {
        if with_engine(|engine| engine.mode == EngineMode::Playback) {
            return Ok(false);
        }

        self.record_char(event.ty as u8)?;

        let mut c: u8 = 0;
        match event.ty {
            EventType::Keystroke => {
                c = Self::encode_keystroke(event.params.0);
                if c == KeystrokeKinds::UnknownKey as u8 {
                    return Ok(false);
                }
                self.record_char(c)?;
            }
            _ => {
                self.record_char(event.params.0 as u8)?;
                self.record_char(event.params.1 as u8)?;
            }
        }

        c = 0;
        if event.control_key {
            c += bit!(1);
        }

        if event.shift_key {
            c += bit!(2);
        }

        self.record_char(c)
    }

    fn encode_keystroke(keystroke: i64) -> u8 {
        let count = KeystrokeKinds::COUNT;
        for i in 0..count {
            if KeystrokeKinds::KEYSTROKE_TABLE[i] == keystroke as u64 {
                return (128 + i) as u8;
            }
        }

        if keystroke < 256 {
            return keystroke as u8;
        }

        KeystrokeKinds::UnknownKey as u8
    }

    pub fn record_keystroke(&mut self,
                            keystroke: KeystrokeKinds,
                            ctrl_key: bool,
                            shift_key: bool)
                            -> Result<bool, Error> {
        self.record_event(&Event { ty: EventType::Keystroke,
                                   params: (keystroke as i64, -1),
                                   control_key: ctrl_key,
                                   shift_key })
    }

    pub fn record_mouseclick(&mut self, x: i16, y: i16, ctrl: bool, shift: bool) -> Result<bool, Error> {
        self.record_event(&Event { ty: EventType::LeftMouseUp,
                                   params: (x as i64, y as i64),
                                   control_key: ctrl,
                                   shift_key: shift })
    }

    pub fn write_header_details(&mut self, path: &Path) -> Result<bool, Error> {
        let mut header_buf: [u8; Self::RECORDING_HEADER_LEN] = [0; Self::RECORDING_HEADER_LEN];

        let ver_str = with_engine(|engine| engine.ver_str.clone());
        let ver_str_bytes = ver_str.as_bytes();
        for i in 0..ver_str.len() {
            header_buf[i] = ver_str_bytes[i];
        }

        header_buf[15] = with_engine(|engine| engine.mode) as u8;
        let mut i = 16usize;
        Self::encode_num_as_bytes(with_engine(|engine| engine.seed), 8, &mut header_buf[i..])?;
        i += 8;
        Self::encode_num_as_bytes(with_engine(|engine| engine.player.borrow().turn_num) as u64,
                                  4,
                                  &mut header_buf[i..])?;

        i += 4;
        Self::encode_num_as_bytes(with_engine(|engine| engine.player.borrow().deepest_lvl) as u64,
                                  4,
                                  &mut header_buf[i..])?;

        i += 4;
        // Self::encode_num_as_bytes(with_engine(|engine| engine.player.borrow().).)

        Ok(true)
    }
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}
