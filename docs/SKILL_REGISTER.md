# Skill & Capability Register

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
