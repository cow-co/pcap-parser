use std::{error::Error, fs::File, io::{BufReader, Error, Read, Seek, SeekFrom}};

use crate::packets;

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
    // TODO Return the errors rather than panicking
    pub fn parse_file(file_path: &str) -> Result<Self, Error> {
        // The raw error message from here should be sufficiently verbose
        let f = File::open(file_path)?;
        let mut header_buf = vec![0; 24];
        f.seek(SeekFrom::Start(0));
        // We want to override the message here, since the raw message won't really describe the underlying problem.
        f.read_exact(&mut header_buf).expect("Provided file is not a valid PCAP!");
        let mut big_endian = true;
        // TODO Test both LE and BE files
        if header_buf[3] == 0x4D {
            big_endian = false;
        } else if header_buf[3] == 0xD4 {
            big_endian = true;
        } else {
            return Result::Err();
        }
        let magic = match big_endian {
            true => u32::from_be_bytes(header_buf[0..4].try_into().unwrap()),
            false => u32::from_le_bytes(header_buf[0..4].try_into().unwrap()),
        };
        if magic != 0xA1B2C3D4 {
            return Result::Err();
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