# rxx - UDP/IPv6 File Transfer & Tunnel Tool

A Rust CLI tool for sending/receiving files over IPv6 and tunneling connections (like SSH) using UDP hole punching and QUIC protocol.

## Features

- **ID-Based Transfer**: Send files using memorable user IDs instead of IPv6 addresses
- **UDP Hole Punching**: Establishes bidirectional UDP communication through firewalls
- **QUIC Protocol**: Reliable, encrypted transfer over UDP
- **File Transfer**: Send and receive files with progress tracking and integrity verification
- **SSH Tunneling**: Tunnel SSH (or any TCP service) through QUIC over UDP
- **Continuous Listening**: Receiver stays active and accepts multiple transfers without restarting
- **User Subfolders**: Optionally organize received files by sender's user ID
- **Progress Indicator**: Real-time progress bar showing bytes transferred and percentage
- **File Integrity**: SHA256 hash verification ensures file integrity
- **Self-Signed Certificates**: Automatic generation with custom certificate support
- **IPv6 Native**: Built for IPv6 networking
- **Central Server**: Optional registration server for ID-to-IP mapping
- **Configurable Ports**: Override default UDP ports (3457/3458) with `--client-port` and `--server-port`
- **Hooks**: Execute custom commands when files are received (see [HOOKS.md](HOOKS.md))
- **Error Handling**: Comprehensive error handling for network and file I/O operations

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/rxx`.

## Usage

### Register Your ID (Optional)

Register a memorable user ID with the central server:

```bash
rxx register <user-id> [OPTIONS]

Arguments:
  <user-id>  User ID (alphanumeric, dots, hyphens, underscores; must start/end with alphanumeric; max 20 chars)

Options:
  --server <url>    Server URL (default: http://rxx.advistatech.com:3457)
```

Example:
```bash
rxx register alice
rxx register alice-bob
rxx register user.name_123 --server http://localhost:3457
```

### Send a File

```bash
rxx send <file> <destination> [OPTIONS]

Arguments:
  <file>         File to send
  <destination>  Destination (IPv6 address or user ID)

Options:
  --cert <path>          Path to custom certificate file
  --key <path>           Path to custom private key file
  --client-port <port>   Local UDP port to bind (default: 3457)
  --server-port <port>   Remote UDP port to target (default: 3458)
```

Example:
```bash
# Send using user ID
rxx send myfile.txt alice

# Send using IPv6 address
rxx send myfile.txt ::1
rxx send document.pdf 2001:db8::1 --cert cert.pem --key key.pem

# Use custom ports
rxx send myfile.txt alice --client-port 4457 --server-port 4458
```

### Receive Files

The receiver runs continuously, accepting multiple file transfers without restarting. It only exits when manually stopped (Ctrl+C).

```bash
rxx receive <source> [OPTIONS]

Arguments:
  <source>  Source (IPv6 address or user ID)

Options:
  -o, --output <path>      Output directory for received files (default: current directory)
  --user-folder            Organize files in subfolders named by sender's user ID
  --cert <path>            Path to custom certificate file
  --key <path>             Path to custom private key file
  --server-port <port>     Local UDP port to bind (default: 3458)
  --client-port <port>     Remote UDP port to target (default: 3457)
```

Example:
```bash
# Receive using user ID
rxx receive bob

# Receive using IPv6 address
rxx receive ::1

# Save to specific directory
rxx receive alice --output /tmp/downloads

# Organize by sender ID (creates subfolder for each sender)
rxx receive bob --output /tmp/downloads --user-folder

# Use custom ports (must match sender's --client-port and --server-port)
rxx receive alice --server-port 4458 --client-port 4457
```

The receiver will display "Waiting for next connection..." between transfers and continue listening for new files.

### Run Registration Server

```bash
rxx server [OPTIONS]

Options:
  --db <path>      Database file path (default: rxx.db)
  --port <port>    Port to listen on (default: 3457)
```

Example:
```bash
rxx server
rxx server --port 8080 --db /var/lib/rxx/registry.db
```

### Tunnel SSH (or other TCP services)

Tunnel a local TCP service (like SSH) through QUIC over UDP. Useful for accessing SSH from behind NATs/firewalls.

**On the receiver side** (the machine with SSH):
```bash
rxx tunnel-accept <source-peer> [OPTIONS]

Arguments:
  <source-peer>           Source peer (IPv6 address or user ID)

Options:
  --target <addr:port>    Local TCP address to forward to (default: 127.0.0.1:22)
  --cert <path>           Path to custom certificate file
  --key <path>            Path to custom private key file
  --server-port <port>    Local UDP port to bind (default: 3458)
  --client-port <port>    Remote UDP port to target (default: 3457)
```

**On the initiator side** (the machine you're tunneling from):
```bash
rxx tunnel <destination-peer> [OPTIONS]

Arguments:
  <destination-peer>      Destination peer (IPv6 address or user ID)

Options:
  --local-port <port>     Local TCP port to listen on (default: 2222)
  --client-port <port>    Local UDP port to bind (default: 3457)
  --server-port <port>    Remote UDP port to target (default: 3458)
```

**Example SSH tunnel setup**:

Receiver (the machine you want to SSH into):
```bash
rxx tunnel-accept alice
```

Initiator (the machine you're connecting from):
```bash
rxx tunnel alice
```

Then SSH through the tunnel:
```bash
ssh -p 2222 user@localhost
```

For custom ports:
```bash
# Receiver
rxx tunnel-accept alice --server-port 4458 --client-port 4457

# Initiator (must use matching ports)
rxx tunnel alice --client-port 4457 --server-port 4458 --local-port 9222
ssh -p 9222 user@localhost
```

### Show IPv6 Addresses

```bash
rxx ip
```

Lists all available IPv6 addresses on your system.

## How It Works

### File Transfer
1. **UDP Hole Punching**: Both peers exchange probe packets to establish a bidirectional UDP channel through NAT/firewalls
2. **QUIC Connection**: After UDP channel is established, a QUIC connection is created (receiver acts as server, sender as client)
3. **File Transfer**: Sender transmits user ID, then file metadata (name, size), followed by file content in 64KB chunks
4. **Integrity Verification**: SHA256 hash is calculated during transfer and verified on the receiver side
5. **Progress Display**: Real-time progress bar shows transfer status
6. **Continuous Operation**: Receiver loops back to accept the next connection after completing a transfer

### SSH Tunneling
1. **UDP Hole Punching**: Same as file transfer — establish bidirectional UDP channel
2. **QUIC Server**: Acceptor side starts a QUIC server on the established UDP port
3. **Local Port Listening**: Initiator listens on a local TCP port (default 2222)
4. **Stream Forwarding**: Each TCP connection to the local port opens a new QUIC bidirectional stream
5. **Bidirectional Proxying**: Data is copied bidirectionally between TCP and QUIC for each stream
6. **Multiple Sessions**: Multiple SSH sessions can run simultaneously over independent QUIC streams

## Certificate Management

### Default Behavior
- Receiver automatically generates a self-signed certificate if none is provided
- Certificate validation is skipped on the client side for simplicity

### Custom Certificates
For production use, you can provide custom certificates:

Generate ECDSA certificate (required for QUIC):
```bash
openssl ecparam -genkey -name prime256v1 -out key.pem
openssl req -new -x509 -key key.pem -out cert.pem -days 365
```

Use custom certificate:
```bash
rxx receive ::1 --cert cert.pem --key key.pem
```

## Technical Details

- **Language**: Rust
- **QUIC Library**: quinn
- **Crypto**: rustls with ring provider
- **Async Runtime**: tokio
- **CLI**: clap
- **Hashing**: SHA256 via sha2 crate
- **Progress**: indicatif

## Architecture

### File Transfer Flow
```
┌─────────────┐                    ┌─────────────┐
│   Sender    │                    │  Receiver   │
│  (Client)   │                    │  (Server)   │
└──────┬──────┘                    └──────┬──────┘
       │                                  │
       │  1. UDP Probe Packets            │
       │─────────────────────────────────>│
       │<─────────────────────────────────│
       │  2. UDP Channel Established      │
       │                                  │
       │  3. QUIC Connection              │
       │─────────────────────────────────>│
       │                                  │
       │  4. File Metadata                │
       │─────────────────────────────────>│
       │                                  │
       │  5. File Content (chunks)        │
       │─────────────────────────────────>│
       │                                  │
       │  6. SHA256 Hash                  │
       │─────────────────────────────────>│
       │                                  │
       │  7. Verification & Completion    │
       └──────────────────────────────────┘
```

### SSH Tunnel Flow
```
┌─────────────┐                    ┌─────────────────┐
│  Initiator  │                    │    Acceptor     │
│  (Listener) │                    │  (SSH Server)   │
└──────┬──────┘                    └────────┬────────┘
       │                                    │
       │  1. UDP Hole Punching              │
       │───────────────────────────────────>│
       │<───────────────────────────────────│
       │                                    │
       │  2. QUIC Connection Established    │
       │                                    │
    ┌───┴──────────────┐                    │
    │                  │                    │
    │ TCP Connection   │                    │
    │ from SSH client  │                    │
    │                  │                    │
    v                  │                    │
  :2222        Open QUIC stream             │
    │           ───────────────────────────>│
    │                              Connect to 127.0.0.1:22
    │          QUIC ←→ TCP                  │
    │  <─────────────────────────────────>  │
    │                                       │
```

## Development

### Build
```bash
cargo build
```

### Test
```bash
cargo test
```

### Format
```bash
cargo fmt --all
```

### Lint
```bash
cargo clippy
```

## Find your IPv6 address 
###  Using Curl
```
# https
curl -6 https://www.cloudflare.com/cdn-cgi/trace
# or http 
curl -6 cloudflare.com/cdn-cgi/trace

```
### Using DNS query
```
dig @2606:4700:4700::1111 -6 ch txt whoami.cloudflare +short
# or 
dig @alex.ns.cloudflare.com -6 ch txt myip.cloudflare +short
```

## License

MIT
