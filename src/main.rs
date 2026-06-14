use std::io;
use std::os::unix::process::CommandExt;
use std::process;
use std::process::Command as ProcessCommand;
use std::process::Stdio;

use clap::{Parser, Subcommand};

use nix::sched::{CloneFlags, unshare};
use nix::unistd::sethostname;

#[derive(Parser, Debug)]
#[command(name = "container")]
#[command(about = "A tiny container runtime from scratch")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Run {
        #[arg(required = true, trailing_var_arg = true)]
        command: Vec<String>,
    },
    Child {
        #[arg(required = true, trailing_var_arg = true)]
        command: Vec<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Run { command } => {
            run(command);
        }
        Command::Child { command } => {
            child(command);
        }
    }
}

fn run(command: Vec<String>) {
    println!("Running command: {:?} as pid {}", command, process::id());

    let mut cmd = ProcessCommand::new("/proc/self/exe");

    cmd.arg("child")
        .args(&command)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    unsafe {
        cmd.pre_exec(|| {
            unshare(CloneFlags::CLONE_NEWUTS)
                .map_err(|err| io::Error::from_raw_os_error(err as i32))?;

            Ok(())
        });
    }

    let status = cmd.status().expect("Failed to execute child process");

    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }
}

fn child(command: Vec<String>) {
    println!("Child command: {:?} as pid {}", command, process::id());

    sethostname("container").expect("Failed to set hostname");

    let program = &command[0];
    let args = &command[1..];

    let status = ProcessCommand::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .expect("Failed to execute command");

    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }
}
