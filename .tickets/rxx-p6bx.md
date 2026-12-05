---
id: rxx-p6bx
status: closed
deps: []
links: []
created: 2026-12-05T03:22:24Z
type: task
priority: 1
assignee: Tiebing Zhang
parent: rxx-8jsg
---
# Extend peer.rs and net.rs to handle IPv4 addresses

Add Ipv4 variant to PeerAddress enum, update parse_peer to detect IPv4 addresses, add resolve_peer_v4 that returns IpAddr (supporting both IPv4 and IPv6 for future use)

## Acceptance Criteria

parse_peer correctly identifies IPv4 addresses; unit tests pass

