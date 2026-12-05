---
id: rxx-xbzv
status: closed
deps: [rxx-1f62]
links: []
created: 2026-12-05T03:22:24Z
type: task
priority: 1
assignee: Tiebing Zhang
parent: rxx-8jsg
tags: [cli, tunnel]
---
# Add tunnel4 and tunnel4-accept subcommands

Add Commands::Tunnel4 (initiator: local TCP port + server IPv4:port) and Commands::Tunnel4Accept (acceptor: bind 0.0.0.0:port, forward to local TCP target). Wire to new direct QUIC helpers.

## Acceptance Criteria

tunnel4 connects and forwards TCP; tunnel4-accept accepts and forwards; existing tunnel commands untouched

