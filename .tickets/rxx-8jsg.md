---
id: rxx-8jsg
status: closed
deps: []
links: []
created: 2026-12-05T03:22:18Z
type: epic
priority: 1
assignee: Tiebing Zhang
---
# Milestone 5: IPv4 Direct Tunnel

Add IPv4 direct tunnel commands (tunnel4/tunnel4-accept) that bypass UDP hole punching by connecting directly to a server with a known public IPv4:port. Cleanly separate from existing IPv6 hole-punch tunnel path.

## Acceptance Criteria

tunnel4 and tunnel4-accept commands work end-to-end over IPv4 QUIC; existing tunnel/tunnel-accept commands unchanged

