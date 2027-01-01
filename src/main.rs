// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams CLI - Lightweight Microsoft Teams client
//!
//! A terminal-based Teams client for Linux.

// Memory safety (docs/security/unsafe-audit.md): every unsafe operation
// sits in its own `unsafe {}` with a `// SAFETY:` comment saying why it is
// sound, also inside an `unsafe fn`.
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

use teams_cli::{api, auth, calling, trouter, tui};

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "teams-cli", version)]
#[command(about = "Lightweight CLI client for Microsoft Teams", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Authenticate with Microsoft Teams
    ///
    /// Signs in with a device code. A profile that signs in through OST
    /// desktop's browser sign-in (which the desktop's embedded apps need)
    /// isn't switched: run ost-desktop to sign it in again, or pass
    /// --device-code. --personal signs in a personal Microsoft account
    /// (outlook.com, hotmail.com, live.com and the like).
    Login {
        /// Force interactive login even if cached token exists
        #[arg(short, long)]
        force: bool,
        /// Sign in with a device code even if this profile uses OST
        /// desktop's browser sign-in (switches the profile to the device code)
        #[arg(long)]
        device_code: bool,
        /// Sign in a personal Microsoft account (Teams free) with a device
        /// code, as Teams' own app for personal accounts does
        #[arg(long)]
        personal: bool,
    },

    /// Log out and clear cached credentials
    Logout,

    /// Show current authentication status
    Status,

    /// List recent chats
    Chats {
        /// Maximum number of chats to show
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },

    /// Read messages from a chat
    Read {
        /// Chat thread ID (from `chats` output)
        chat_id: String,

        /// Maximum number of messages to show
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },

    /// Send a message
    Send {
        /// Chat thread ID (from `chats` output)
        #[arg(short, long)]
        to: String,

        /// Message content
        message: String,
    },

    /// Find or start the 1:1 chat with someone and print its id
    ///
    /// Finds the chat, or creates it as Teams does when you first message
    /// someone, so `send` can post to it. Running it again prints the same
    /// id and creates nothing.
    ChatWith {
        /// Their mail address or sign-in name (someone@example.com), or
        /// their MRI (8:orgid:<object id>)
        who: String,
    },

    /// List joined teams and their channels
    Teams,

    /// Show current user info (verify auth works)
    Whoami,

    /// Connect to Trouter WebSocket push service
    Trouter {
        /// Answer incoming calls automatically, with the microphone (an
        /// echo test); off unless given
        #[arg(long)]
        auto_answer: bool,
    },

    /// Get/set presence status
    Presence {
        /// New status: available, busy, dnd, away, offline
        #[arg(short, long)]
        set: Option<String>,
    },

    /// Place a test call to yourself (self-call)
    CallTest {
        /// Duration in seconds to keep the call active
        #[arg(short, long, default_value = "15")]
        duration: u64,

        /// Enable call recording via recorder bot injection
        #[arg(long)]
        record: bool,

        /// Call the Echo / Call Quality Tester bot instead of channel meeting
        #[arg(long)]
        echo: bool,

        /// 1:1 chat thread ID to call (e.g., 19:guid1_guid2@unq.gbl.spaces)
        #[arg(long)]
        thread: Option<String>,

        /// Enable camera capture (V4L2) for video send (requires video-capture feature)
        #[arg(long)]
        camera: bool,

        /// Enable video display window for received video (requires video-capture feature)
        #[arg(long)]
        display: bool,

        /// Use 1kHz test tone instead of real microphone (debug mode)
        #[arg(long)]
        tone: bool,
    },

    /// Test microphone capture: record 3 seconds then play back
    #[cfg(feature = "audio")]
    MicTest,

    /// Test camera capture: record 3 seconds then play back in SDL2 window
    #[cfg(feature = "video-capture")]
    CamTest,

    /// Launch the terminal user interface
    Tui,

    /// Show the TLS key exchange OST offers, and the TLS version, group
    /// and cipher each Microsoft service it uses negotiates (one direct
    /// handshake each, no sign-in; docs/security/cryptography.md)
    TlsCheck {
        /// Hosts to check instead of the Microsoft services OST uses
        hosts: Vec<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging differently for TUI vs CLI mode.
    // TUI mode captures logs to a buffer (displayed in debug pane).
    // CLI mode logs to stderr as usual.
    let filter_str = if cli.verbose { "debug" } else { "info" };

    if matches!(cli.command, Commands::Tui) {
        // TUI mode: capture logs to a buffer for in-TUI display.
        let log_buffer = tui::LogBuffer::new();
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| filter_str.into()),
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(false)
                    .with_ansi(false)
                    .with_writer(teams_cli::feedback::Scrubbed(log_buffer.clone())),
            )
            .init();

        let ended = tui::run(log_buffer).await;
        auth::renewal_saved(RENEWAL_LIMIT).await;
        return ended;
    }

    // CLI mode: log to stderr.
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| filter_str.into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_writer(teams_cli::feedback::Scrubbed(std::io::stderr)),
        )
        .init();

    let ended = run(cli.command).await;
    auth::renewal_saved(RENEWAL_LIMIT).await;
    ended
}

/// A sign-in renewal still under way as the program ends has this long to
/// reach its save (TASK-1192).
const RENEWAL_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

async fn run(command: Commands) -> Result<()> {
    match command {
        Commands::Login {
            force,
            device_code,
            personal,
        } => {
            tracing::info!("Starting authentication flow...");
            auth::login(force, device_code, personal).await?;
        }
        Commands::Logout => {
            tracing::info!("Logging out...");
            auth::logout().await?;
        }
        Commands::Status => {
            auth::status().await?;
        }
        Commands::Teams => {
            api::list_teams().await?;
        }
        Commands::Whoami => {
            api::whoami().await?;
        }
        Commands::Chats { limit } => {
            tracing::info!("Fetching chats...");
            api::list_chats(limit).await?;
        }
        Commands::Read { chat_id, limit } => {
            api::read_messages(&chat_id, limit).await?;
        }
        Commands::Send { to, message } => {
            tracing::info!("Sending message...");
            api::send_message(&to, &message).await?;
        }
        Commands::ChatWith { who } => {
            api::chat_with(&who).await?;
        }
        Commands::Trouter { auto_answer } => {
            trouter::connect_and_run(auto_answer).await?;
        }
        Commands::CallTest {
            duration,
            record,
            echo,
            thread,
            camera,
            display,
            tone,
        } => {
            // About 1 Echo call in 5 is never answered: the service turns
            // it into a hostless meeting with only us in it (TASK-0018).
            // Redial then, as a person would.
            for attempt in 1..=3 {
                let result = calling::call_test::run_call_test(
                    duration,
                    record,
                    echo,
                    thread.clone(),
                    camera,
                    display,
                    tone,
                )
                .await?;
                if !result.callee_never_joined || attempt == 3 {
                    break;
                }
                tracing::warn!("Redialing (attempt {} of 3)", attempt + 1);
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            }
        }
        #[cfg(feature = "audio")]
        Commands::MicTest => {
            calling::audio::mic_test()?;
        }
        #[cfg(feature = "video-capture")]
        Commands::CamTest => {
            calling::camera::cam_test()?;
        }
        Commands::Presence { set } => match set {
            Some(status) => {
                tracing::info!("Setting presence to {}...", status);
                api::set_presence(&status).await?;
            }
            None => {
                api::get_presence().await?;
            }
        },
        Commands::TlsCheck { hosts } => {
            println!("{}", teams_cli::tls::summary());
            let hosts: Vec<String> = if hosts.is_empty() {
                teams_cli::tls::MICROSOFT_HOSTS
                    .iter()
                    .map(|h| h.to_string())
                    .collect()
            } else {
                hosts
            };
            let results = tokio::task::spawn_blocking(move || {
                hosts
                    .into_iter()
                    .map(|h| {
                        let r = teams_cli::tls::probe(&h);
                        (h, r)
                    })
                    .collect::<Vec<_>>()
            })
            .await?;
            for (host, r) in results {
                match r {
                    Ok(hs) => println!(
                        "{host:<44} {hs}{}",
                        if hs.post_quantum() {
                            "  (post-quantum)"
                        } else {
                            ""
                        }
                    ),
                    Err(e) => println!("{host:<44} failed: {e:#}"),
                }
            }
        }
        // TUI is handled above with early return.
        Commands::Tui => unreachable!(),
    }

    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod cli_tests;
