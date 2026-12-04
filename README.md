<p align="center">
  <a href="https://codemonitor.codigocentral.com.br/">
    <img src="site/assets/og.png" alt="Code Monitor: know what is wrong with your servers before your users do" width="100%">
  </a>
</p>

<p align="center">
  <a href="https://codemonitor.codigocentral.com.br/"><b>Website</b></a> ·
  <a href="https://codemonitor.codigocentral.com.br/pt/">Português</a> ·
  <a href="https://github.com/codigocentral/code-monitor/releases/latest">Download</a> ·
  <a href="#-installation--quick-start">Quick start</a> ·
  <a href="docs/editions.md">Editions</a>
</p>

<p align="center">
  <a href="https://github.com/codigocentral/code-monitor/actions/workflows/ci.yml"><img src="https://github.com/codigocentral/code-monitor/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--or--later-blue.svg" alt="License: AGPL-3.0-or-later"></a>
  <a href="https://github.com/codigocentral/code-monitor/releases/latest"><img src="https://img.shields.io/github/v/release/codigocentral/code-monitor" alt="Latest release"></a>
</p>

# Code Monitor

> **Lightweight multi-server monitoring built in Rust**

Code Monitor is a **high-performance, low-overhead system monitoring platform** that combines the immediacy and simplicity of `htop` with the multi-node visibility and alerting of modern observability stacks. Engineered from scratch in pure Rust for maximum efficiency, predictability, and memory safety.

<p align="center">
  <img src="site/assets/tui-processes.webp" alt="monitor-client: processes of the selected server, with CPU, memory and status" width="100%">
</p>

---

## 🚀 Key Highlights & Capabilities

### Core Values
- ⚡ **Ultra-lightweight:** Consumes under 1.5% CPU and ~15MB RAM on monitored servers (up to 10x lighter than Python/Go agents).
- 🖥️ **Terminal-native TUI:** Clean, keyboard-driven dashboard over SSH with zero web browser dependency.
- 🔒 **100% On-Premise & Privacy-First:** Telemetry and server metrics remain entirely within your private infrastructure.
- 📦 **Single Static Binary:** Self-contained executable with zero runtime dependencies.
- 🔐 **Hardened Security:** End-to-end TLS encryption and token-based authentication.
- 🚨 **Threshold Alerts:** Built-in alerting supporting Discord, Slack, and generic webhooks.

### Server Agent (`monitor-server`)
- **System Metrics:** Real-time CPU, RAM, Swap, Disk I/O, Network interfaces, Processes, and systemd units.
- **Container Telemetry:** Docker container enumeration, resource consumption, and health status.
- **Database Clusters:** PostgreSQL and MariaDB metrics (connection pools, cache hit ratios, running queries).
- **Dual Interface:** High-speed streaming gRPC API + HTTP health/readiness endpoints (`/health`, `/ready`, `/metrics` with collector figures and audit findings for Prometheus — see [docs/prometheus-metrics.md](docs/prometheus-metrics.md)).

### Client Dashboard (`monitor-client`)
- Interactive Terminal UI (TUI) powered by `ratatui` / `crossterm`.
- Multi-server switching from a single pane of glass.
- 9 dedicated operational tabs: Overview, Services, Processes, Network, Containers, Postgres, MariaDB, Systemd, TLS.
- Local historical metric caching using embedded SQLite.

---

## 📸 Screenshots

<table>
  <tr>
    <td width="50%"><img src="site/assets/tui-processes.webp" alt="Processes tab: every process of the selected server with CPU, memory, swap and status"></td>
    <td width="50%"><img src="site/assets/tui-network.webp" alt="Network tab: interfaces with traffic and listening ports flagged by scope"></td>
  </tr>
  <tr>
    <td align="center"><b>Processes</b>: filter, sort and drill into any server</td>
    <td align="center"><b>Network</b>: interfaces, traffic and ports open to the world</td>
  </tr>
</table>

---

## 🏛️ System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                       ADMIN / WORKSTATION                       │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │  monitor-client (Rust TUI)                              │    │
│  │  ├── TUI Dashboard (crossterm / ratatui)                │    │
│  │  ├── Local Historical Storage (SQLite / rusqlite)       │    │
│  │  └── Alert Manager (Discord / Slack / Webhook)          │    │
│  └─────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
                               │
                               │ gRPC streaming over TLS (Tonic / Prost)
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                     MONITORED SERVERS (FLEET)                   │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │  monitor-server (Rust Daemon)                           │    │
│  │  ├── System Collectors (sysinfo / /proc reader)         │    │
│  │  ├── Docker & Database Collectors (Postgres / MariaDB)  │    │
│  │  ├── gRPC Service (Tonic gRPC Server)                   │    │
│  │  └── Health & Prometheus HTTP Server (Axum)             │    │
│  └─────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────┘
```

---

## 📂 Repository & Crate Structure

This repository is structured as a Cargo workspace:

```
code-monitor/
├── Cargo.toml                         # Workspace definition (members: shared, server, client)
├── AGENTS.md                          # Comprehensive technical guidelines for AI agents & developers
├── CLAUDE.md                          # Session guide, sibling repos, and publication rules
├── BUILD.md / WINDOWS_BUILD.md        # Detailed build, cross-compilation, and platform instructions
├── CONTRIBUTING.md                    # Guidelines for open-source contributors
├── PLANO-MESTRE-OPEN-SOURCE.md        # Product roadmap and open-source strategy
├── scripts/
│   ├── publish-to-github.sh           # Safe release pipeline (filters internal data via .publishignore)
│   └── generate-certs.sh              # Script to generate TLS certificates
├── shared/                            # Shared data types, gRPC protobufs, and utilities
│   ├── proto/monitor.proto            # gRPC protocol buffer service definitions
│   └── src/                           # Common models, configuration schemas, and error types
├── server/                            # monitor-server daemon
│   └── src/                           # Metric collectors, gRPC endpoints, Axum HTTP server
└── client/                            # monitor-client TUI application
    └── src/                           # Terminal UI views, event loop, connection manager, SQLite
```

---

## 📦 Installation & Quick Start

### 1. Automated Installation (Linux / macOS)
```bash
curl -sSL https://github.com/codigocentral/code-monitor/releases/latest/download/install.sh | sudo bash
```

### 2. Windows (PowerShell Administrator)
```powershell
iwr https://github.com/codigocentral/code-monitor/releases/latest/download/install.ps1 -UseB | iex
```

### 3. Running the Server Daemon
```bash
# Initialize default configuration
sudo monitor-server --config /etc/code-monitor/config.toml init

# Run the server daemon
sudo systemctl start code-monitor-server
# Or run directly:
./monitor-server --address 0.0.0.0 --port 50051
```

### 4. Installing and Opening the Client TUI

The client is the terminal dashboard you run on your own machine. Install it
with the same script, choosing the client component:

```bash
# Linux / macOS
curl -sSL https://github.com/codigocentral/code-monitor/releases/latest/download/install.sh | sudo bash -s -- --component client
```

```powershell
# Windows (PowerShell)
$env:CODE_MONITOR_COMPONENT = "client"
iwr https://github.com/codigocentral/code-monitor/releases/latest/download/install.ps1 -UseB | iex
```

Each monitored server needs three things: its address, the gRPC port
(`50051` by default) and its access token. Print the token **on the server**:

```bash
sudo monitor-server --config /etc/code-monitor/config.toml show-token
```

Then, on your machine, register the server once and open the dashboard:

```bash
monitor-client add --name web-01 --address 203.0.113.10 --token <token>
monitor-client            # opens the dashboard
```

You can also add servers from inside the dashboard with `a`, or interactively
with `monitor-client connect 203.0.113.10`.

#### Using the dashboard

The dashboard connects to every configured server when it opens; while a
server is connecting its panel shows *Connecting…*. Select a server in the left
column and:

| Key | Action |
|---|---|
| `Enter` | Connect to (or disconnect from) the selected server |
| `1`–`9`, `Tab` | Switch tabs: Overview, Services, Processes, Network, Containers, Postgres, MariaDB, Systemd, TLS |
| `↑` `↓` / `j` `k` | Move between servers or rows |
| `a` / `Del` | Add / remove a server |
| `t` | Set the selected server's token |
| `A` | Alerts |
| `s` | Settings |
| `?` | Help with every shortcut |
| `q` | Quit |

#### Where the client keeps its files

The client reads the same configuration from any directory. It looks for it in
this order:

1. `--config <path>`
2. the `CODE_MONITOR_CLIENT_CONFIG` environment variable
3. `./client-config.toml`, if it exists (layout used up to 0.2.x)
4. `~/.config/code-monitor/client-config.toml` on Linux and macOS
   (`$XDG_CONFIG_HOME` is honoured), `%APPDATA%\code-monitor\client-config.toml`
   on Windows

The local metrics history (`code-monitor.db`) and, while the dashboard is open,
its log (`client.log`) are stored next to the configuration file. The configuration holds access tokens, so it is written
owner-only (`0600`, in a `0700` directory).

Other useful commands: `monitor-client list` shows the configured servers,
`monitor-client monitor` prints metrics without the dashboard (add
`--format json` for scripts), and `monitor-client --help` lists everything.

---

## 🛠️ Development & Testing

### Prerequisites
- **Rust Toolchain:** 1.75+ (`rustup default stable`)
- **Protocol Buffers Compiler:** `protoc` (required by `prost-build` / `tonic-build`)
- **OpenSSL / pkg-config:** Required on Linux builds (`sudo apt install pkg-config libssl-dev protobuf-compiler`)

### Commands
```bash
# Build the entire workspace
cargo build --workspace

# Run all unit and integration tests
cargo test --workspace

# Check lints with Clippy
cargo clippy --workspace -- -D warnings

# Build release binaries
cargo build --release --workspace

# Run server locally
cargo run -p server -- --config config.example.toml

# Run client locally
cargo run -p client
```

---

## 🤖 Guidelines for Developers and AI Agents

1. **Safety and Panic Prevention:**
   - Collector threads inside `server/` must **never panic**. Always handle missing metrics or failing system calls gracefully using `Option` or `Result` and fall back to zero/empty values.
   - Do not use `unwrap()` or `expect()` in production collector paths.
2. **Asynchronous Concurrency:**
   - Network streaming and HTTP endpoints use **Tokio**. Blocking I/O (such as file reads or heavy system queries) must run on `tokio::task::spawn_blocking` to avoid stalling the async reactor.
3. **gRPC Protocol Contracts:**
   - Any modification to message schemas must occur in `shared/proto/monitor.proto`. Run `cargo build` to trigger `tonic-build` code generation.
4. **Sibling Repositories & Confidentiality:**
   - This project is part of a triad: `code-monitor` (public product code), `code-monitor-ops` (private fleet infrastructure), and `code-monitor-clientes` (private client data).
   - **Never commit real server hostnames, VPN IPs, customer tokens, or private secrets to this repository.**
   - All external releases are filtered through `scripts/publish-to-github.sh` respecting `.publishignore`.
   - Before implementing complex changes or collectors, consult [`AGENTS.md`](AGENTS.md) and [`CLAUDE.md`](CLAUDE.md).

---

## 🧩 Editions

Code Monitor follows an open-core model:

- **Community (AGPL-3.0)** — available now, free, unlimited servers: agent, terminal dashboard, all collectors and audit findings, Discord/Slack/webhook alerts, and Prometheus `/metrics`.
- **Pro (self-hosted)** *(coming soon)* — web dashboard, centralized long-term history, multi-user RBAC, SSO/OIDC, and reports.
- **Cloud (managed)** *(coming soon)* — everything in Pro, hosted by Código Central.
- **Enterprise** *(on request)* — dedicated support with SLA, assisted installation, isolated environment, and custom annual contract.

See [docs/editions.md](docs/editions.md) for the full comparison, rollout details, and licensing boundary.

---

## 🤝 Contributing

Pull requests on GitHub are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) for setup, testing, and CLA requirements.

Primary development takes place in our internal GitLab repository and is published to GitHub via a filtered sync script. Maintainers review GitHub PRs and bring accepted changes into GitLab before publishing to `main`.

---

## 📝 License

This project is licensed under the GNU Affero General Public License, version 3
or later (AGPL-3.0-or-later) - see the [LICENSE](LICENSE) file for details.

Releases published before this change (up to and including the GitHub
snapshot of 2026-11-13) remain available under the MIT License.

Contributions require agreeing to the [Contributor License Agreement](CLA.md).
