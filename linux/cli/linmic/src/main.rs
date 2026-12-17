use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;
#[derive(Parser)]
#[command(version, about = "Control LinMic without opening a GUI")]
struct Args {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Status {
        #[arg(long)]
        json: bool,
    },
    Stats {
        #[arg(long)]
        watch: bool,
    },
    Devices,
    Mute,
    Unmute,
    ToggleMute,
    Disconnect,
    Pair,
    Forget {
        id: String,
    },
    PipewireInfo,
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
}
#[derive(Subcommand)]
enum ConfigCommand {
    Show,
    Set { key: String, value: String },
}
fn print_status(v: &serde_json::Value) {
    let text = |k: &str| v[k].as_str().unwrap_or("-");
    let number = |k: &str| v[k].as_f64().unwrap_or(0.);
    let phone = match v["phone"].as_str() {
        Some(p) => format!("{p} ({})", text("address")),
        None => "no phone".into(),
    };
    println!("State: {} · {}", text("state"), phone);
    println!(
        "PipeWire: {} (node {}) · profile {} · gain {:.1} dB",
        if v["pipewire_connected"].as_bool().unwrap_or(false) {
            "connected"
        } else {
            "disconnected"
        },
        v["node_id"],
        text("profile"),
        number("gain_db")
    );
    println!(
        "Latency (estimated): {:.1} ms · RTT {:.1} ms · jitter {:.1} ms",
        number("estimated_latency_ms"),
        number("rtt_ms"),
        number("jitter_ms")
    );
    println!(
        "Loss: {:.2}% · buffer {:.0} ms · RMS {:.1} dB · peak {:.1} dB",
        number("loss_percent"),
        number("jitter_buffer_ms"),
        number("rms_db"),
        number("peak_db")
    );
    println!(
        "Health: {} · muted: {} · {} {} kHz · {} · encrypted: {}",
        text("health"),
        v["muted"].as_bool().unwrap_or(false),
        text("codec"),
        number("rate") / 1000.,
        if v["pairing_active"].as_bool() == Some(true) {
            "pairing open"
        } else {
            "pairing closed"
        },
        v["encrypted"].as_bool().unwrap_or(false)
    );
}
fn main() -> Result<()> {
    let a = Args::parse();
    let watch = matches!(a.command, Command::Stats { watch: true });
    let status_json = matches!(&a.command, Command::Status { json: true });
    let v = match a.command {
        Command::Status { .. } => json!({"type":"status"}),
        Command::Stats { .. } => json!({"type":"stats"}),
        Command::Devices => json!({"type":"devices"}),
        Command::Mute => json!({"type":"mute"}),
        Command::Unmute => json!({"type":"unmute"}),
        Command::ToggleMute => json!({"type":"toggle-mute"}),
        Command::Disconnect => json!({"type":"disconnect"}),
        Command::Pair => json!({"type":"pair"}),
        Command::Forget { id } => json!({"type":"forget","id":id}),
        Command::PipewireInfo => json!({"type":"pipewire-info"}),
        Command::Config {
            command: ConfigCommand::Show,
        } => json!({"type":"config-show"}),
        Command::Config {
            command: ConfigCommand::Set { key, value },
        } => json!({"type":"config-set","key":key,"value":value}),
    };
    loop {
        let response = linmic_ipc::request(v.clone())?;
        if let Some(e) = response.get("error") {
            anyhow::bail!("{e}")
        }
        if v["type"] == "status" && !status_json {
            print_status(&response);
        } else {
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        if !watch {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    Ok(())
}
