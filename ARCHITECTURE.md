<!-- PRAGYA APPROVED BASELINE P0-ARCH-1 P0-SEQ-1 -->
> The project lead approved [P0-ARCH-1](PRAGYA_AUDIT_V2/audit/ARCHITECTURE_DECISIONS.md) and [P0-SEQ-1](PRAGYA_AUDIT_V2/audit/CANONICAL_BUILD_SEQUENCE.md), with ten recorded conditions. Those two files are the authoritative architecture and phase sequence. Conflicting phase, ownership or optional-scope statements below are historical and superseded. All twelve official EduCRM requirements remain mandatory.
>
> Phase 0 remains BLOCKED pending mandatory independent evidence. No later phase is approved. Final runtime verification requires fresh builds of current source. Optional AI follows independent dataset, privacy, database-integrity and reproducibility validation. Local-only channel demonstrations must be labeled simulations. Material architecture deviations require lead approval. See the [active task queue](PRAGYA_AUDIT_V2/audit/TASK_QUEUE.md).

# System architecture
Use a modular monolith with a separately permissioned contact vault and optional local ML worker. Keep PostgreSQL private. Caddy terminates TLS; staff routes require approved network and enrolled device credentials. Public intake and provider callbacks are separate, narrowly scoped routes with no student read access.

```mermaid
flowchart TD
 A[Staff browser] --> B[Caddy TLS and access boundary]
 B --> C[Axum policy enforcement]
 C --> D[Admissions CRM]
 C --> E[Contact vault]
 C --> F[Communication gateway]
 C --> G[Audit ledger]
 D --> H[(PostgreSQL)]
 E --> H
 F --> E
 F --> I[Seven channel adapters]
 I --> J[Unified timeline]
 G --> K[Local ML worker]
 K --> L[Manager alerts]
 M[Public intake and callbacks] --> N[Restricted ingress]
 N --> F
 N --> D
```

## Boundaries
Browser receives masked contact fields only; gateway resolves destinations internally. Provider receives only necessary data for approved delivery. Use transactional outbox for delivery events and retries. Separate database roles for CRM, vault and audit. No public database port. Production device attestation, external audit anchoring and managed keys are separate milestones. A simulated network flag is not real network enforcement.
