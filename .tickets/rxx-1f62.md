---
id: rxx-1f62
status: closed
deps: [rxx-p6bx]
links: []
created: 2026-12-05T03:22:24Z
type: task
priority: 1
assignee: Tiebing Zhang
parent: rxx-8jsg
---
# Add quic_direct module with IPv4 connect/accept helpers

Add connect_direct (client, binds 0.0.0.0:0, connects to server SocketAddr) and start_server_v4 (binds 0.0.0.0:port) in quic.rs or a new module. No hole punching involved.

## Acceptance Criteria

Client can establish QUIC connection to a server at a known IPv4:port without hole punching

