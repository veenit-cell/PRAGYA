 <div align="center">

# PRAGYA

### Intelligent Education Relationship Management

**Secure by Design. Intelligent by Architecture. Built for Education.**

An AI-assisted EduCRM platform designed to streamline student admissions, empower counsellors, monitor operational risks and enable data-driven institutional decisions.

![Rust](https://img.shields.io/badge/Backend-Rust-000000?style=for-the-badge&logo=rust)
![Svelte](https://img.shields.io/badge/Frontend-SvelteKit-FF3E00?style=for-the-badge&logo=svelte)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL-4169E1?style=for-the-badge&logo=postgresql)
![Python](https://img.shields.io/badge/AI-Python-3776AB?style=for-the-badge&logo=python)
![Vercel](https://img.shields.io/badge/Deployment-Vercel-000000?style=for-the-badge&logo=vercel)

[Live Application](https://pragya-web-seven.vercel.app/) ·
[API Health](https://pragya-api.vercel.app/health) ·
[Repository](https://github.com/veenit-cell/PRAGYA) ·
[Test Evidence](https://github.com/veenit-cell/PRAGYA/actions/runs/52183769933)

</div>

---

## 01 — Overview

PRAGYA is an education-focused Customer Relationship Management platform that brings admissions management, counsellor workflows, institutional analytics and explainable AI-assisted risk monitoring into a unified system.

Unlike conventional CRM platforms, PRAGYA emphasizes controlled access to student information, operational accountability and responsible intelligence.

## 02 — The Problem

Educational institutions often struggle with:

- Fragmented student and admission records.
- Manual counsellor workflows.
- Limited visibility into admission pipelines.
- Uncontrolled access to sensitive student information.
- Insufficient operational accountability.
- Limited detection of unusual staff activity.

PRAGYA addresses these challenges through a centralized, multi-tenant and security-conscious architecture.

## 03 — Core Capabilities

| Module | Capability |
| :--- | :--- |
| Admissions CRM | Student intake and lead management |
| Counsellor Workspace | Lead allocation, tasks and follow-ups |
| Manager Dashboard | Operational and admission analytics |
| AI Risk Engine | Explainable staff-session anomaly alerts |
| Access Management | Role, network and device-based controls |
| Audit System | Traceable operational activity |
| Communication | Consent-aware simulated channel actions |
| Multi-Tenancy | Tenant-scoped data access |

## 04 — System Architecture

```mermaid
flowchart TD
    A[Institutional Users] --> B[SvelteKit Frontend]
    B --> C[Rust API]
    C --> D[Authentication and Authorization]
    D --> E[CRM and Business Logic]
    E --> F[(Neon PostgreSQL)]
    C --> G[Session Telemetry]
    G --> H[AI Risk Engine]
    H --> I[Explainable Risk Events]
    I --> F
    E --> J[Audit Records]
    J --> F
    F --> K[Manager Analytics]
    K --> B
```

The system separates presentation, business logic, persistence and risk analysis while maintaining tenant-scoped authorization.

## 05 — AI Intelligence

PRAGYA's AI subsystem focuses on unusual staff-session behavior rather than assigning predictive scores to students.

```mermaid
flowchart LR
    A[Session Telemetry] --> B[Feature Extraction]
    B --> C[Rule-Based Inference]
    C --> D[Explainable Advisory]
    D --> E[Risk Dashboard]
    D --> F[Audit Linkage]
```

### AI capabilities

- Session-based behavioral monitoring.
- Validated feature extraction.
- Explainable rule-based inference.
- Stable risk-event identifiers.
- Duplicate-event prevention.
- Tenant-scoped risk visibility.
- Rust and Python inference parity.

AI-generated alerts are advisory and require human review. The current production implementation is rules-based and has not been calibrated using real institutional behavior.

## 06 — Security Architecture

Security is integrated into the application architecture.

| Security Layer | Implementation |
| :--- | :--- |
| Password Protection | Argon2 password hashing |
| Authorization | Role and tenant-scoped access |
| Network Controls | Approved office-network restrictions |
| Device Controls | Registered-device validation |
| Session Security | Session-bound authentication controls |
| Data Privacy | Masked sensitive CRM records |
| Accountability | Operational audit records |
| Consent | Consent-aware simulated channel actions |

Security controls have been tested on selected production workflows. Exhaustive security verification and independent audit remain pending.

## 07 — Technology Stack

| Layer | Technology |
| :--- | :--- |
| Frontend | SvelteKit, TypeScript |
| Backend | Rust |
| Database | PostgreSQL, Neon |
| AI Research | Python |
| Production Inference | Rust |
| Browser Testing | Playwright |
| CI/CD | GitHub Actions |
| Hosting | Vercel |
| Version Control | Git, GitHub |

## 08 — Repository Structure

```text
PRAGYA/
├── api/             # Rust backend
├── web/             # SvelteKit frontend
├── ml/              # AI research and inference
├── migrations/      # Database migrations
├── infra/           # Infrastructure configuration
├── scripts/         # Development and utility scripts
├── docs/            # Architecture and documentation
├── .github/         # CI workflows
├── .env.example     # Environment template
└── README.md
```

## 09 — Production Deployment

| Service | URL |
| :--- | :--- |
| Frontend | https://pragya-web-seven.vercel.app/ |
| Backend | https://pragya-api.vercel.app/ |
| Health | https://pragya-api.vercel.app/health |
| Readiness | https://pragya-api.vercel.app/ready |

The production deployment uses Vercel and Neon PostgreSQL.

Protected application workflows require authorized synthetic demo credentials, an approved network and an enrolled device.

## 10 — Verification and Testing

| Verification | Recorded Result |
| :--- | :--- |
| Production health and readiness | HTTP 200 |
| Owner-executed Core integration | Passed |
| Owner-executed AI Risk integration | Passed |
| Rust/Python inference parity | Passed |
| Cross-tenant isolation scenario | Passed |
| Risk-event deduplication | Passed |
| Audit linkage scenario | Passed |
| Consented simulated action | Passed |
| Independent audit | Pending |

### Recorded owner verification

```text
Core Integration
1 passed (54.3 seconds)

AI Risk Integration
1 passed (30.1 minutes)
```

[View recorded inference parity CI run](https://github.com/veenit-cell/PRAGYA/actions/runs/52183769933)

These results represent the tested release and scenarios, not exhaustive verification of every requirement.

## 11 — Getting Started

Clone the repository:

```bash
git clone https://github.com/veenit-cell/PRAGYA.git
cd PRAGYA
git checkout release/pragya-integrated
```

### Prerequisites

- Node.js and npm
- Rust and Cargo
- Python
- PostgreSQL or authorized Neon access

Follow the repository's setup documentation for environment configuration, database migrations, synthetic data and service startup.

Never commit real credentials, device tokens or production environment files.

## 12 — Demonstration

A three-minute production demonstration has been recorded.

The private recording is maintained separately from the public repository and is available through the project owner.

### Demonstration workflow

1. Authorized staff authentication.
2. Admissions and CRM workflow.
3. Counsellor task management.
4. Manager analytics.
5. Explainable AI risk monitoring.
6. Audit and tenant isolation controls.

## 13 — Documentation

The project submission includes:

- System architecture.
- Requirements traceability matrix.
- Security implementation note.
- Infrastructure cost estimate.
- AI evaluation evidence.
- Third-party notices.
- Demonstration script.
- Final handover documentation.

## 14 — Current Limitations

- External communication delivery is simulated.
- AI alerts are advisory and not production-calibrated.
- Some workflow and security-control coverage remains partial.
- Cost projections are estimates.
- Frontend usability and authentication review is ongoing.
- Independent audit remains pending.

## 15 — Roadmap

- Premium enterprise-grade user experience.
- Expanded browser-based authentication usability.
- External communication provider integration.
- Comprehensive security and workflow verification.
- Real-world AI calibration and evaluation.
- Independent security audit.

---

<div align="center">

## PRAGYA

**Building smarter, safer and more accountable educational institutions.**

Built with Rust · SvelteKit · PostgreSQL · Python

[Explore PRAGYA](https://pragya-web-seven.vercel.app/) ·
[View Source](https://github.com/veenit-cell/PRAGYA)

</div>
