# Skill & Capability Register

## Codex Phase 1

| Skill or capability | Source | Use and result |
|---|---|---|
| gstack `autoplan`, `plan-eng-review`, `review` | `D:/SDG HACKATHON/gstack` v1.91.2.0 | Consulted planning, scope and review guidance for the existing workspace and Phase 1 diff. Git Bash could parse the startup script. Full workflows were deferred because startup may write persistent gstack state. |
| gstack `qa-only`, `investigate`, `cso`, `ship` | Same checkout | Discovered. Live browser QA, formal security audit and release workflows are outside the checks performed here. The Windows CSO launcher was absent from the inspected checkout. |
| PDF | Codex PDF skill 26.1221.11919 | Read the skill and extracted the original one-page case's text locally using its embedded character maps. The host had no Poppler or PDF Python package. |
| Rust, PostgreSQL and contract testing | Cargo and Docker checks, Node and Python already present | No dedicated Rust or direct PostgreSQL skill was found in the installed skill catalog. Cargo and Docker remain unavailable. Node and Python provided local static and fixture checks. |

Maintained per [`PRAGYA_MASTER_BUILD.md`](../PRAGYA_MASTER_BUILD.md) §0. Records actual installed skills and capabilities inspected on 2026-12-26 without invoking unrelated skills or guessing slash commands.

## Discovered Installed Skills & Capabilities (Antigravity Session)

| Name | Source / Path | Scope & Relevance | Invocation / Status | Output / Notes |
|---|---|---|---|---|
| `find-skills` | `C:\Users\veeni\.agents\skills\find-skills\SKILL.md` | Skill discovery & installation | Inspected; not invoked | No unapproved external skills installed |
| `generative_ui` | `C:\Users\veeni\.gemini\antigravity\builtin\skills\generative_ui\SKILL.md` | Inline HTML/SVG chat widgets | Inspected; not applicable to SvelteKit app source | Used standard SvelteKit engineering workflow |
| `ui-plugin-navigation` | `C:\Users\veeni\.gemini\antigravity\builtin\skills\ui-plugin-navigation\SKILL.md` | Antigravity IDE plugin pane shortcuts | Inspected; not applicable to EduCRM web app | — |
| `reverse-engineer-anything` | `C:\Users\veeni\.agents\skills\reverse-engineer-anything\SKILL.md` | Binary/web reverse engineering | Inspected; explicitly skipped for source workspace | — |
| `supabase` | `C:\Users\veeni\.agents\skills\supabase\SKILL.md` | Supabase projects | Inspected; not applicable (PostgreSQL + SQLx stack) | — |
| `gepeto`, `pinokio`, `rea-video` | `.agents/skills` / `.gemini/config/skills` | App launchers / video breakdown | Unrelated to Phase 1 frontend | Not invoked |
| `browser` subagent | Built-in Antigravity Chrome DevTools subagent | Browser QA & visual checks | Available; pending live server outside sandbox | Will be used in Phase 6/7 browser verification |

## Observed Gaps
- **`gstack` (referred to as GTACK)**: Not found in `C:\Users\veeni\.agents\skills`, `C:\Users\veeni\.gemini\config\skills`, or `C:\Users\veeni\.claude\skills` during Antigravity inspection. Earlier Codex review in [`REVIEWS.md`](../REVIEWS.md) also reported `Bash/Service/CreateInstance/E_ACCESSDENIED` when consulting global gstack.
- **Dedicated Accessibility / SvelteKit / Rust / Security Skills**: None installed locally; standard local engineering checks (`svelte-check`, `vite build`, Node contract tests, HTTP route probes) used instead.
- **MCP Servers**: Only `Roblox_Studio` MCP server is connected in this session (unrelated to PRAGYA CRM).
