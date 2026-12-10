use std::net::IpAddr;

struct Endpoint {
    ip: IpAddr, // Until I ferret out a more appropriate type
    port: u16,
}

struct LayerInfo {
    
}

struct Packet {
    src: Endpoint,
    dst: Endpoint,
    size: usize,
    tcpip_layer2_info: LayerInfo,
    tcpip_layer3_info: LayerInfo,
    tcpip_layer4_info: LayerInfo,
    content: &'static Vec<u8>,
}

impl Packet {
    pub fn new(content: &Vec<u8>, size: usize, layer2_info: LayerInfo) -> Self {
        Self {
            src: Endpoint {
                ip: IpAddr::V4(),
                port: 11111,
            },
            dst: Endpoint { ip: IpAddr::V4(()), port: 443 },
            size: size,
            tcpip_layer2_info: layer2_info,
            tcpip_layer3_info: LayerInfo {  },
            tcpip_layer4_info: LayerInfo {  },
            content: content,
        }
    }

    /// Parses the content of the packet to populate the other fields that aren't set via 
    /// `new()`
    pub fn parse_content(&mut self) {

    }
}