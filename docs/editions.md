# Code Monitor Editions

Code Monitor is developed by Código Central under an open-core model with four
editions: **Community**, **Pro**, **Cloud**, and **Enterprise**.

- **Community** is free and open source under **AGPL-3.0-or-later**, available
  today with no server limit.
- **Pro**, **Cloud**, and **Enterprise** are commercial editions that will be
  released progressively as each tier is ready. Final pricing will be announced
  at the launch of each paid plan.

---

## Edition comparison

| Capability | Community | Pro (Self-hosted) | Cloud (Managed) | Enterprise |
|---|---|---|---|---|
| **Status** | Available now | Coming soon | Coming soon | On request |
| **Deployment** | Self-hosted | Self-hosted | Hosted by Código Central | Self-hosted, isolated, or dedicated |
| **License** | AGPL-3.0-or-later | Commercial | Commercial (SaaS) | Commercial (annual contract) |
| **Monitored servers** | Unlimited | Per-server license | Per-server subscription | Custom |
| **Server agent (`monitor-server`) & all collectors** | Included | Included | Included | Included |
| **Terminal dashboard (`monitor-client` TUI)** | Included | Included | Included | Included |
| **Audit checks & findings** | Included | Included | Included | Included |
| **Discord, Slack & webhook alerts** | Included | Included | Included | Included |
| **Prometheus `/metrics`, `/findings`, `/health`, `/ready`** | Included | Included | Included | Included |
| **TLS / mTLS gRPC encryption** | Included | Included | Included | Included |
| **Local client SQLite history & CSV/JSON export** | Included | Included | Included | Included |
| **Web dashboard** | — | Included | Included | Included |
| **Centralized long-term history (configurable retention)** | — | Included | Included | Included |
| **Multi-user access & roles (RBAC)** | — | Included | Included | Included |
| **Single sign-on (SSO / OIDC)** | — | Included | Included | Included |
| **Reports** | — | Included | Included | Included |
| **Managed control plane (agent-only setup)** | — | — | Included | Optional |
| **Support** | Community | Commercial | Commercial | Dedicated with SLA |
| **Assisted installation & onboarding** | — | — | — | Included |
| **Isolated / air-gapped environment** | Self-managed | Self-managed | — | Included |

---

## Editions in detail

### Community (AGPL-3.0)

Designed for individual developers, sysadmins, homelabs, and teams that want
lightweight monitoring directly from the terminal or integrated with an
existing Prometheus stack.

Community includes the full core product with no artificial server cap:

- `monitor-server` agent and `monitor-client` terminal dashboard (TUI)
- All built-in collectors: CPU, memory, swap, kernel PSI memory pressure, disk
  pressure, processes, network interfaces and listening ports, Docker
  containers and image/compose drift, PostgreSQL, MariaDB, systemd units,
  scheduled jobs, and TLS certificates
- Structured audit findings and Prometheus-compatible `/metrics` plus
  `/findings`, `/health`, and `/ready`
- Threshold alerts over Discord, Slack, and generic webhooks
- TLS and optional mTLS for gRPC connections
- Local SQLite storage and CSV/JSON export on the client

### Pro (Self-hosted)

Designed for teams that want to keep all monitoring data on their own
infrastructure while adding collaboration, browser access, and centralized
long-term retention.

Includes everything in Community, plus:

- Web dashboard for fleet-wide visibility
- Centralized long-term metric and finding history with configurable retention
- Multi-user accounts with role-based access control (RBAC)
- Single sign-on (SSO / OIDC)
- Reports

### Cloud (Managed)

Designed for teams that want the full Pro experience without operating or
maintaining the central monitoring control plane.

Includes everything in Pro, hosted and maintained by Código Central — you only
install and run `monitor-server` on the machines you want to monitor.

### Enterprise

Designed for organizations with formal operational, compliance, or contractual
requirements.

Includes everything in Pro or Cloud, plus:

- Dedicated support with SLA
- Assisted installation and onboarding
- Isolated or air-gapped deployment environments
- Tailored annual commercial contract

---

## Rollout and pricing

- **Community** is available immediately via
  [GitHub Releases](https://github.com/codigocentral/code-monitor/releases/latest).
- **Pro**, **Cloud**, and **Enterprise** are released progressively as each
  plan's capabilities are completed.
- **Pricing:** Pro and Cloud are planned on a per-server basis, and Enterprise
  on a custom annual contract. Final prices will be published when each paid
  plan launches.

To join the waiting list for **Pro** or **Cloud**, or to discuss an
**Enterprise** deployment, contact
[contato@codigocentral.com.br](mailto:contato@codigocentral.com.br).

---

## Licensing and open-core boundary

- The open-source Community edition in this repository is licensed under the
  **GNU Affero General Public License, version 3 or later (AGPL-3.0-or-later)**
  — see [`LICENSE`](../LICENSE).
- Releases published prior to this license change (up to and including the
  GitHub snapshot of 2026-11-13) remain available under the MIT License.
- Commercial features for Pro, Cloud, and Enterprise live in separate private
  modules/repositories and are distributed under commercial licenses.
- Contributors retain copyright to their contributions and agree to the
  [Contributor License Agreement (`CLA.md`)](../CLA.md), enabling Código
  Central to keep Community open under AGPL-3.0 while offering commercial
  editions sustainably.
