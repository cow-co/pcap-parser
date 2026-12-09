# Design

Covering both high-level software design, and the UI design.

## Main Data Abstractions

### PCAP

- Represents the actual PCAP file
- Includes the following info:
  - `PCAPInfo`: Basically the information from the file header. Versions etc.
- Since we'll be somewhat paginating/streaming the actual packets, we won't store a structure containing all of the packets in here.
- So this will be a fairly lean abstraction, probably just the metadata plus some methods for loading the file and paginating through the packets.

### Packet

- Represents a single packet parsed form the PCAP file
- Contains information such as:
  - `src`: of type `endpoint`
    - `port`
    - `ip`
  - `dest`: of type `endpoint`
    - `port`
    - `ip`
  - `size`: in bytes
  - `packet_type`: of type `PacketType`:
    - `tcpip_layer3`: `tcp` or `udp`
    - `tcpip_layer4`: `http`, `ssh`, etc
  - `packet_content`: raw bytes


## UI Design

- Basically two views:
  - Summary view
  - Content view