use anyhow::Result;
use clap::{Parser, Subcommand};
use std::net::Ipv6Addr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

mod cert;
mod config;
mod db;
mod net;
mod peer;
mod quic;
mod server;
mod udp;

static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn is_debug() -> bool {
    DEBUG.load(Ordering::Relaxed)
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::is_debug() {
            println!($($arg)*);
        }
    };
}

#[derive(Parser)]
#[command(name = "rxx")]
#[command(version, about = "UDP/IPv6 File Transfer Tool", long_about = None)]
struct Cli {
    /// Enable debug logging
    #[arg(long, global = true)]
    debug: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Send a file to a remote peer
    Send {
        /// File to send
        file: PathBuf,

        /// Destination (IPv6 address or user ID)
        destination: String,

        /// Path to custom certificate file
        #[arg(long)]
        cert: Option<PathBuf>,

        /// Path to custom private key file
        #[arg(long)]
        key: Option<PathBuf>,

        /// Local UDP port to bind (client side of hole punch)
        #[arg(long, default_value_t = udp::CLIENT_PORT)]
        client_port: u16,

        /// Remote UDP port to target (server side of hole punch)
        #[arg(long, default_value_t = udp::SERVER_PORT)]
        server_port: u16,
    },
    /// Receive a file from a remote peer
    Receive {
        /// Source (IPv6 address or user ID)
        source: String,

        /// Output directory for received files
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Create subfolder named after sender's user ID
        #[arg(long)]
        user_folder: bool,

        /// Path to custom certificate file
        #[arg(long)]
        cert: Option<PathBuf>,

        /// Path to custom private key file
        #[arg(long)]
        key: Option<PathBuf>,

        /// Local UDP port to bind (server side of hole punch)
        #[arg(long, default_value_t = udp::SERVER_PORT)]
        server_port: u16,

        /// Remote UDP port to target (client side of hole punch)
        #[arg(long, default_value_t = udp::CLIENT_PORT)]
        client_port: u16,
    },
    /// Run the registration server
    Server {
        /// Database file path
        #[arg(long, default_value = "rxx.db")]
        db: String,

        /// Port to listen on
        #[arg(long, default_value = "3457")]
        port: u16,
    },
    /// Register user ID with the server
    Register {
        /// User ID to register (alphanumeric, dots, hyphens, underscores; must start/end with alphanumeric; max 20 chars)
        id: String,

        /// Server URL
        #[arg(long, default_value = "http://rxx.advistatech.com:3457")]
        server: String,
    },
    /// Open a local TCP port and tunnel it to a remote peer over QUIC (initiator side)
    Tunnel {
        /// Destination peer (IPv6 address or user ID)
        destination: String,

        /// Local TCP port to listen on (connect SSH to this port)
        #[arg(long, default_value = "2222")]
        local_port: u16,

        /// Local UDP port to bind (client side of hole punch)
        #[arg(long, default_value_t = udp::CLIENT_PORT)]
        client_port: u16,

        /// Remote UDP port to target (server side of hole punch)
        #[arg(long, default_value_t = udp::SERVER_PORT)]
        server_port: u16,
    },
    /// Accept tunnel connections from a remote peer and forward to a local TCP target (acceptor side)
    TunnelAccept {
        /// Source peer (IPv6 address or user ID)
        source: String,

        /// Local TCP address to forward streams to
        #[arg(long, default_value = "127.0.0.1:22")]
        target: String,

        /// Path to custom certificate file
        #[arg(long)]
        cert: Option<std::path::PathBuf>,

        /// Path to custom private key file
        #[arg(long)]
        key: Option<std::path::PathBuf>,

        /// Local UDP port to bind (server side of hole punch)
        #[arg(long, default_value_t = udp::SERVER_PORT)]
        server_port: u16,

        /// Remote UDP port to target (client side of hole punch)
        #[arg(long, default_value_t = udp::CLIENT_PORT)]
        client_port: u16,
    },
    /// Open a local TCP port and tunnel it to a server with a known public IPv4:port over QUIC
    /// (no hole punching — server must have a public IP and UDP port)
    Tunnel4 {
        /// Server address as host:port or IPv4:port (e.g. 1.2.3.4:3458)
        server: String,

        /// Local TCP port to listen on (connect SSH to this port)
        #[arg(long, default_value = "2222")]
        local_port: u16,
    },
    /// Accept direct IPv4 QUIC tunnel connections and forward to a local TCP target
    /// (no hole punching — this side must have a public IP and UDP port)
    Tunnel4Accept {
        /// UDP port to listen on for incoming QUIC connections
        #[arg(long, default_value = "3458")]
        port: u16,

        /// Local TCP address to forward streams to
        #[arg(long, default_value = "127.0.0.1:22")]
        target: String,

        /// Path to custom certificate file
        #[arg(long)]
        cert: Option<std::path::PathBuf>,

        /// Path to custom private key file
        #[arg(long)]
        key: Option<std::path::PathBuf>,
    },
    /// Show available IPv6 addresses
    Ip,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    DEBUG.store(cli.debug, Ordering::Relaxed);

    match cli.command {
        Commands::Send {
            file,
            destination,
            cert,
            key,
            client_port,
            server_port,
        } => {
            println!(
                "Send mode: file={:?}, destination={}, cert={:?}, key={:?}",
                file, destination, cert, key
            );

            let config = config::Config::load().ok();

            let dest = destination.clone();
            let cfg = config.clone();
            let resolver = move || {
                let d = dest.clone();
                let c = cfg.clone();
                Box::pin(async move { net::resolve_peer(&d, c.as_ref()).await })
                    as std::pin::Pin<Box<dyn std::future::Future<Output = Result<Ipv6Addr>> + Send>>
            };

            // Perform UDP hole punching
            let peer_addr = udp::punch_hole(resolver, false, client_port, server_port).await?;

            // Create QUIC client config
            let client_config = quic::create_client_config()?;

            // Connect to QUIC server using the same port and address as UDP hole punching
            let local_ipv6 = net::get_local_ipv6()?;
            let bind_addr = format!("[{}]:{}", local_ipv6, client_port).parse()?;
            let connection = quic::connect_client(client_config, bind_addr, peer_addr).await?;

            println!(
                "QUIC connection established to {}",
                connection.remote_address()
            );

            // Send file — use user_id from config or default to "unknown"
            let user_id = config
                .as_ref()
                .map(|c| c.user_id.as_str())
                .unwrap_or("unknown");
            quic::send_file(&connection, &file, user_id).await?;

            // Close connection gracefully and wait for acknowledgment
            debug!("DEBUG [MAIN]: Closing connection gracefully...");
            connection.close(0u32.into(), b"transfer complete");
            connection.closed().await;
            debug!("DEBUG [MAIN]: Connection closed");

            println!("File transfer completed successfully");
        }
        Commands::Receive {
            source,
            output,
            user_folder,
            cert,
            key,
            client_port,
            server_port,
        } => {
            println!(
                "Receive mode: source={}, output={:?}, user_folder={}, cert={:?}, key={:?}",
                source, output, user_folder, cert, key
            );

            let config = config::Config::load().ok();

            let output_base = output.unwrap_or_else(|| PathBuf::from("."));

            loop {
                println!("\nWaiting for next connection...");

                let src = source.clone();
                let cfg = config.clone();
                let resolver = move || {
                    let s = src.clone();
                    let c = cfg.clone();
                    Box::pin(async move { net::resolve_peer(&s, c.as_ref()).await })
                        as std::pin::Pin<
                            Box<dyn std::future::Future<Output = Result<Ipv6Addr>> + Send>,
                        >
                };

                // Perform UDP hole punching
                let peer_addr =
                    match udp::punch_hole(resolver, true, client_port, server_port).await {
                        Ok(addr) => addr,
                        Err(e) => {
                            eprintln!("Error during UDP hole punching: {}", e);
                            continue;
                        }
                    };

                // Generate or load certificate
                let cert_key = if let (Some(cert_path), Some(key_path)) = (&cert, &key) {
                    match cert::load_cert_from_file(cert_path, key_path) {
                        Ok(ck) => ck,
                        Err(e) => {
                            eprintln!("Error loading certificate: {}", e);
                            continue;
                        }
                    }
                } else {
                    match cert::generate_self_signed_cert() {
                        Ok(ck) => ck,
                        Err(e) => {
                            eprintln!("Error generating certificate: {}", e);
                            continue;
                        }
                    }
                };

                // Create QUIC server config
                let server_config = match quic::create_server_config(&cert_key) {
                    Ok(sc) => sc,
                    Err(e) => {
                        eprintln!("Error creating server config: {}", e);
                        continue;
                    }
                };

                // Start QUIC server on the same port and address as UDP hole punching
                let local_ipv6 = match net::get_local_ipv6() {
                    Ok(ip) => ip,
                    Err(e) => {
                        eprintln!("Error getting local IPv6: {}", e);
                        continue;
                    }
                };
                let bind_addr = format!("[{}]:{}", local_ipv6, server_port).parse()?;
                let endpoint = match quic::start_server(server_config, bind_addr).await {
                    Ok(ep) => ep,
                    Err(e) => {
                        eprintln!("Error starting QUIC server: {}", e);
                        continue;
                    }
                };

                // Accept incoming connection
                println!("Waiting for QUIC connection from {}...", peer_addr);
                let incoming = match endpoint.accept().await {
                    Some(inc) => inc,
                    None => {
                        eprintln!("No incoming connection");
                        continue;
                    }
                };
                let connection = match incoming.await {
                    Ok(conn) => conn,
                    Err(e) => {
                        eprintln!("Error accepting connection: {}", e);
                        continue;
                    }
                };

                println!(
                    "QUIC connection accepted from {}",
                    connection.remote_address()
                );

                // Receive file
                match quic::receive_file(&connection, &output_base, user_folder, config.as_ref())
                    .await
                {
                    Ok(_) => println!("File transfer completed successfully"),
                    Err(e) => eprintln!("Error during file transfer: {}", e),
                }
            }
        }
        Commands::Server { db, port } => {
            println!("Starting server: db={}, port={}", db, port);
            server::run_server(&db, port).await?;
        }
        Commands::Register { id, server } => {
            // Validate ID format
            if id.is_empty() || id.len() > 20 {
                anyhow::bail!("ID must be between 1 and 20 characters");
            }

            let first = id.chars().next().unwrap();
            let last = id.chars().last().unwrap();
            if !first.is_alphanumeric() || !last.is_alphanumeric() {
                anyhow::bail!("ID must start and end with alphanumeric characters");
            }

            if !id
                .chars()
                .all(|c| c.is_alphanumeric() || c == '.' || c == '-' || c == '_')
            {
                anyhow::bail!(
                    "ID can only contain alphanumeric characters, dots, hyphens, and underscores"
                );
            }

            let ipv6 = net::get_local_ipv6()?;
            println!("Registering ID '{}' with IPv6 {}...", id, ipv6);

            let client = reqwest::Client::new();
            let response = client
                .post(format!("{}/register", server))
                .json(&serde_json::json!({
                    "id": id,
                    "ipv6": ipv6.to_string()
                }))
                .send()
                .await?;

            if response.status().is_success() {
                let body: serde_json::Value = response.json().await?;
                let nonce = body["nonce"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("Server did not return nonce"))?
                    .to_string();

                let config = config::Config {
                    user_id: id.clone(),
                    server_url: server.clone(),
                    nonce: Some(nonce),
                    hooks: None,
                };
                config.save()?;
                println!("Successfully registered ID '{}'", id);
            } else if response.status() == reqwest::StatusCode::CONFLICT {
                anyhow::bail!("ID '{}' is already registered", id);
            } else {
                anyhow::bail!("Registration failed: {}", response.status());
            }
        }
        Commands::Tunnel {
            destination,
            local_port,
            client_port,
            server_port,
        } => {
            let config = config::Config::load().ok();

            let dest = destination.clone();
            let cfg = config.clone();
            let resolver = move || {
                let d = dest.clone();
                let c = cfg.clone();
                Box::pin(async move { net::resolve_peer(&d, c.as_ref()).await })
                    as std::pin::Pin<Box<dyn std::future::Future<Output = Result<Ipv6Addr>> + Send>>
            };

            println!("Tunnel mode: punching hole to {}...", destination);
            let peer_addr = udp::punch_hole(resolver, false, client_port, server_port).await?;

            let client_config = quic::create_client_config()?;
            let local_ipv6 = net::get_local_ipv6()?;
            let bind_addr = format!("[{}]:{}", local_ipv6, client_port).parse()?;
            let connection = quic::connect_client(client_config, bind_addr, peer_addr).await?;

            println!(
                "QUIC connection established to {}",
                connection.remote_address()
            );

            quic::tunnel_forward(Arc::new(connection), local_port).await?;
        }
        Commands::TunnelAccept {
            source,
            target,
            cert,
            key,
            client_port,
            server_port,
        } => {
            let config = config::Config::load().ok();

            let src = source.clone();
            let cfg = config.clone();
            let resolver = move || {
                let s = src.clone();
                let c = cfg.clone();
                Box::pin(async move { net::resolve_peer(&s, c.as_ref()).await })
                    as std::pin::Pin<Box<dyn std::future::Future<Output = Result<Ipv6Addr>> + Send>>
            };

            println!("Tunnel accept mode: punching hole from {}...", source);
            let _peer_addr = udp::punch_hole(resolver, true, client_port, server_port).await?;

            let cert_key = if let (Some(cert_path), Some(key_path)) = (&cert, &key) {
                cert::load_cert_from_file(cert_path, key_path)?
            } else {
                cert::generate_self_signed_cert()?
            };

            let server_config = quic::create_server_config(&cert_key)?;
            let local_ipv6 = net::get_local_ipv6()?;
            let bind_addr = format!("[{}]:{}", local_ipv6, server_port).parse()?;
            let endpoint = quic::start_server(server_config, bind_addr).await?;

            println!("Waiting for tunnel connection, forwarding to {}...", target);
            quic::tunnel_accept(endpoint, target).await?;
        }
        Commands::Tunnel4 { server, local_port } => {
            // Parse server address — must be host:port or IPv4:port
            let server_addr: std::net::SocketAddr = server.parse().map_err(|_| {
                anyhow::anyhow!(
                    "Invalid server address '{}'. Expected format: <ip>:<port> (e.g. 1.2.3.4:3458)",
                    server
                )
            })?;

            println!(
                "Tunnel4 mode: connecting directly to {} (no hole punching)...",
                server_addr
            );

            let client_config = quic::create_client_config()?;
            let connection = quic::connect_direct(client_config, server_addr).await?;

            println!(
                "QUIC connection established to {}",
                connection.remote_address()
            );

            quic::tunnel_forward(Arc::new(connection), local_port).await?;
        }
        Commands::Tunnel4Accept {
            port,
            target,
            cert,
            key,
        } => {
            let cert_key = if let (Some(cert_path), Some(key_path)) = (&cert, &key) {
                cert::load_cert_from_file(cert_path, key_path)?
            } else {
                cert::generate_self_signed_cert()?
            };

            let server_config = quic::create_server_config(&cert_key)?;
            let endpoint = quic::start_server_direct(server_config, port).await?;

            println!(
                "Tunnel4Accept listening on 0.0.0.0:{}, forwarding to {}...",
                port, target
            );

            quic::tunnel_accept(endpoint, target).await?;
        }
        Commands::Ip => {
            let addrs = net::get_all_ipv6()?;

            println!("Available IPv6 addresses:\n");
            for (i, info) in addrs.iter().enumerate() {
                let marker = if i == 0 { " [RECOMMENDED]" } else { "" };
                let temp_flag = if info.is_temporary {
                    " (temporary)"
                } else {
                    " (stable)"
                };
                let scope = match info.scope {
                    net::Ipv6Scope::Global => "global",
                    net::Ipv6Scope::UniqueLocal => "unique-local",
                    net::Ipv6Scope::LinkLocal => "link-local",
                };

                println!("  {}{}", info.addr, marker);
                println!("    Interface: {}", info.interface);
                println!("    Type: {}{}", scope, temp_flag);
                println!();
            }

            println!(
                "The recommended address will be used by default for send/receive operations."
            );
        }
    }

    Ok(())
}
