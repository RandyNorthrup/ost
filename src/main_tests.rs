// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The command line: what each subcommand and flag parses to.

use super::*;
use clap::CommandFactory;
use clap::error::ErrorKind;

fn parse(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("teams-cli").chain(args.iter().copied()))
        .unwrap_or_else(|e| panic!("{args:?}: {e}"))
}

fn refused(args: &[&str]) -> ErrorKind {
    match Cli::try_parse_from(std::iter::once("teams-cli").chain(args.iter().copied())) {
        Ok(_) => panic!("{args:?} was accepted"),
        Err(e) => e.kind(),
    }
}

#[test]
fn the_command_line_definition_is_consistent() {
    Cli::command().debug_assert();
}

#[test]
fn login_flags() {
    let cli = parse(&["login"]);
    assert!(!cli.verbose);
    assert!(matches!(
        cli.command,
        Commands::Login {
            force: false,
            device_code: false,
            personal: false
        }
    ));
    let cli = parse(&["login", "-f", "--device-code", "--personal", "-v"]);
    assert!(cli.verbose, "--verbose is global");
    assert!(matches!(
        cli.command,
        Commands::Login {
            force: true,
            device_code: true,
            personal: true
        }
    ));
}

#[test]
fn plain_subcommands() {
    assert!(matches!(parse(&["logout"]).command, Commands::Logout));
    assert!(matches!(parse(&["status"]).command, Commands::Status));
    assert!(matches!(parse(&["teams"]).command, Commands::Teams));
    assert!(matches!(parse(&["whoami"]).command, Commands::Whoami));
    // Calls are answered automatically only when asked.
    assert!(matches!(
        parse(&["trouter"]).command,
        Commands::Trouter { auto_answer: false }
    ));
    assert!(matches!(
        parse(&["trouter", "--auto-answer"]).command,
        Commands::Trouter { auto_answer: true }
    ));
    assert!(matches!(parse(&["tui"]).command, Commands::Tui));
    assert!(parse(&["--verbose", "status"]).verbose);
}

#[cfg(feature = "audio")]
#[test]
fn the_microphone_test_is_a_subcommand_with_audio() {
    assert!(matches!(parse(&["mic-test"]).command, Commands::MicTest));
}

#[test]
fn chats_and_read_take_a_limit() {
    assert!(matches!(
        parse(&["chats"]).command,
        Commands::Chats { limit: 20 }
    ));
    assert!(matches!(
        parse(&["chats", "--limit", "5"]).command,
        Commands::Chats { limit: 5 }
    ));
    match parse(&["read", "19:abc@thread.v2", "-l", "3"]).command {
        Commands::Read { chat_id, limit } => {
            assert_eq!(chat_id, "19:abc@thread.v2");
            assert_eq!(limit, 3);
        }
        _ => panic!("not read"),
    }
    match parse(&["read", "19:x@unq.gbl.spaces"]).command {
        Commands::Read { limit, .. } => assert_eq!(limit, 20),
        _ => panic!("not read"),
    }
    assert_eq!(
        refused(&["chats", "--limit", "many"]),
        ErrorKind::ValueValidation
    );
    assert_eq!(refused(&["read"]), ErrorKind::MissingRequiredArgument);
}

#[test]
fn send_needs_a_recipient_and_a_message() {
    match parse(&["send", "--to", "19:chat", "hello there"]).command {
        Commands::Send { to, message } => {
            assert_eq!(to, "19:chat");
            assert_eq!(message, "hello there");
        }
        _ => panic!("not send"),
    }
    assert_eq!(
        refused(&["send", "hello"]),
        ErrorKind::MissingRequiredArgument
    );
}

#[test]
fn chat_with_needs_someone() {
    match parse(&["chat-with", "ann@x.test"]).command {
        Commands::ChatWith { who } => assert_eq!(who, "ann@x.test"),
        _ => panic!("not chat-with"),
    }
    assert_eq!(refused(&["chat-with"]), ErrorKind::MissingRequiredArgument);
}

#[test]
fn presence_reads_or_sets() {
    assert!(matches!(
        parse(&["presence"]).command,
        Commands::Presence { set: None }
    ));
    match parse(&["presence", "-s", "busy"]).command {
        Commands::Presence { set } => assert_eq!(set.as_deref(), Some("busy")),
        _ => panic!("not presence"),
    }
}

#[test]
fn call_test_defaults_and_flags() {
    match parse(&["call-test"]).command {
        Commands::CallTest {
            duration,
            record,
            echo,
            thread,
            camera,
            display,
            tone,
        } => {
            assert_eq!(duration, 15);
            assert!(!record && !echo && !camera && !display && !tone);
            assert_eq!(thread, None);
        }
        _ => panic!("not call-test"),
    }
    let flags = [
        "call-test",
        "-d",
        "60",
        "--record",
        "--echo",
        "--thread",
        "19:a_b@unq.gbl.spaces",
        "--camera",
        "--display",
        "--tone",
    ];
    match parse(&flags).command {
        Commands::CallTest {
            duration,
            record,
            echo,
            thread,
            camera,
            display,
            tone,
        } => {
            assert_eq!(duration, 60);
            assert!(record && echo && camera && display && tone);
            assert_eq!(thread.as_deref(), Some("19:a_b@unq.gbl.spaces"));
        }
        _ => panic!("not call-test"),
    }
}

#[test]
fn unknown_or_missing_subcommands_are_refused() {
    assert_eq!(refused(&["frobnicate"]), ErrorKind::InvalidSubcommand);
    assert_eq!(
        refused(&[]),
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    );
    assert_eq!(refused(&["status", "--nope"]), ErrorKind::UnknownArgument);
    assert_eq!(refused(&["--version"]), ErrorKind::DisplayVersion);
}
