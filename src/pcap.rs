use std::{fmt, fs::File, io::{BufReader, Error, Read, Seek, SeekFrom}};

use crate::packets;

#[derive(Debug, Clone)]
struct PCAPParseError;

impl fmt::Display for PCAPParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Input file is not a valid PCAP!")
    }
}

struct Version {
    major: u16,
    minor: u16,
}

enum LinkType {

}

pub struct PCAPInfo {
    timestamp_nanos: bool,  // Whether the timestamps are seconds and nanoseconds (or, if false, seconds and microseconds)
    version: Version,
    max_capture_size: u32,
    link_type: LinkType,
    fcs_enable: bool,
    fcs_bits: u8,   // NOTE: Only the bottom 3 bits are meaningful
}

pub struct PCAP {
    info: PCAPInfo,
}

impl PCAP {
    pub fn parse_file(file_path: &str) -> Result<Self, PCAPParseError> {
        let f_res = File::open(file_path).map_err(|_| PCAPParseError);
        let f = match f_res {
            Ok(file) => file,
            Err(e) => return Err(e),
        };

        let mut header_buf = vec![0; 24];
        f.seek(SeekFrom::Start(0));
        let read_res = f.read_exact(&mut header_buf).map_err(|_| PCAPParseError);
        if read_res.is_err() {
            return Err(PCAPParseError);
        }

        let mut big_endian = true;
        // TODO Test both LE and BE files
        if header_buf[3] == 0x4D {
            big_endian = false;
        } else if header_buf[3] == 0xD4 {
            big_endian = true;
        } else {
            return Err(PCAPParseError);
        }
        let magic = match big_endian {
            true => u32::from_be_bytes(header_buf[0..4].try_into().unwrap()),
            false => u32::from_le_bytes(header_buf[0..4].try_into().unwrap()),
        };
        if magic != 0xA1B2C3D4 {
            return Err(PCAPParseError);
        }

        let major = match big_endian {
            true => u16::from_be_bytes(header_buf[4..6].try_into().unwrap()),
            false => u16::from_le_bytes(header_buf[4..6].try_into().unwrap()),
        };
        let minor = match big_endian {
            true => u16::from_be_bytes(header_buf[6..8].try_into().unwrap()),
            false => u16::from_le_bytes(header_buf[6..8].try_into().unwrap()),
        };
        let max = match big_endian {
            true => u32::from_be_bytes(header_buf[16..20].try_into().unwrap()),
            false => u32::from_le_bytes(header_buf[16..20].try_into().unwrap()),
        };
        let fcs_content = match big_endian {
            true => u8::from_be_bytes(header_buf[20..21].try_into().unwrap()),
            false => u8::from_le_bytes(header_buf[20..21].try_into().unwrap()),
        };
        let link = match big_endian {
            true => u32::from_be_bytes(header_buf[21..24].try_into().unwrap()),
            false => u32::from_le_bytes(header_buf[21..24].try_into().unwrap()),
        };
        Result::Ok(Self {
            info: PCAPInfo {
                timestamp_nanos: !big_endian,
                version: Version {
                    major: major,
                    minor: minor,
                },
                max_capture_size: max,
                // TODO Fill out the rest
            }
        })
    }
}