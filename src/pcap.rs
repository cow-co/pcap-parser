use crate::packets;

struct Version {
    major: u16,
    minor: u16,
}

enum LinkType {

}

pub struct PCAPInfo {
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
    pub fn parse_file(file_path: &str) -> Self {
        
    }
}