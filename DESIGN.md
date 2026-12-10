# Design

Covering both high-level software design, and the UI design.

## Main Data Abstractions

### PCAP

- Represents the actual PCAP file
- Includes the following info:
  - `PCAPInfo`: Basically the information from the file header. Versions, link layer capture type, etc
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
  - `tcpip_layer3_info`: of type `LayerInfo`
    - `type`: `tcp` or `udp`
    - `protocol_specific`: varies based on protocol (eg. TCP will have connection ID)
  - `tcpip_layer4_info`: of type `LayerInfo`:
    - `type`: `http`, `ssh`, etc
    - `protocol_specific`: varies based on protocol (eg. HTTP might have the headers, request method, etc)
  - `packet_content`: raw bytes


## UI Design

- Basically two views:
  - Summary view
    - A table showing the key information
    - Paginated
    - Each row has a row number next to it
  - Content view
    - Hex dump on left side (or at the top)
    - Decoded (UTF-8) on the right side (or bottom)
- Simple keyboard inputs
  - In summary view, enter the `:e <row number>` to switch to content view for that row
  - In content view, if TCP, press arrow keys to move back and forth along the TCP stream
  - In content view, press Backspace to go back to summary screen
  - Enter `:f <file path>` to load that file
  - Enter `:q` to quit
  - These should be reasonable comfortable for users of vi(m) and such