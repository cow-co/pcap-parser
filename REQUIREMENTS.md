# Requirements

This short document outlines the high-level requirements for the PCAP parser. This won't be going to the depth that a real production system would want, but will be sufficient to guide the development of this project as a hobby endeavour. It should also provide some background to certain decisions that may be made during development.

## Overall Guiding Objective

To create a tool which can parse and visualise network packets read from PCAP files, in the terminal.

## The Requirements

| ID     | Summary                                                                                | Remarks                                                                                                                       |
| ------ | -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| PC-001 | Must be able to parse compliant PCAP files                                             | PCAP format defined [here](https://datatracker.ietf.org/doc/id/draft-gharris-opsawg-pcap-00.html#name-general-file-structure) |
| PC-002 | Must be able to parse UDP packets                                                      |                                                                                                                               |
| PC-003 | Must be able to parse TCP packets                                                      |                                                                                                                               |
| PC-004 | For TCP packets, must be able to correlate packets which belong to the same connection |                                                                                                                               |
| PC-005 | Must be able to display key information for each packet in a "summary" format | "Key information" may include (for example): src/dest IPs, ports, packet (TCP/IP) layer 3 type (ie. UDP/TCP), (TCP/IP model) layer 4 type (eg. SSH, HTTP, etc), packet size |
| PC-006 | Hex dump of a packet's content should be accessible | Likely via "drilling in to" a packet summary from the "main view" |
| PC-007 | Some TCP/IP Model Layer 4 types must be identified | The exact types are TBD |
| PC-008 | Visualisation must be via a terminal interface | |
| PC-009 | Different files should be able to be selected and loaded in while the program is running | |
| PC-010 | Builds must be available for Linux x86_64 |  |
| PC-011 | Builds should be available for Windows x86_64 |  |
| PC-012 | Builds may be available for ARM64 |  |
| PC-013 | Definitive builds must be automated | eg. via GitHub Actions |
| PC-014 | Definitive builds must be immutable and signed |  |
| PC-015 | The packet parsing implementation should be decoupled from the visualisation capability so that the former can be incorporated easily into other codebases | This facilitates potentially using the parsing capability as a module into a red teaming implant. |