# LEZ Program Registry - standing instructions

## Product
- LEZ program registry. Spec: docs/ideation/LP-0023.md. Architecture: docs/ideation/final-architecture.md. Plans: docs/ideation/plan-overview.md, docs/ideation/plan.md (local only, gitignored).
- Final-doc outputs go in docs/ideation/ (final-architecture.md, plan-overview.md, plan.md).

## Orchestration
- Main session is an ORCHESTRATOR: it does not do the work itself; it steers agents.
- Workers run SEQUENTIALLY (never in parallel on the same files). Worker = Sonnet, high effort.
- Worker hits an unsolvable error -> fixer = Opus, high effort. Opus fails -> Fable 5.2, high effort.
- All three use skills /ponytail:ponytail and /i-have-adhd:i-have-adhd (if not installed, say so and continue without it), plus other relevant skills (browse https://www.skillleaderboard.com/; inspect before installing).
- Agent tasks: short, small parts, only relevant context (no bloat, nothing missing). Give each a timeout and retry limit (max 2 retries); check back in reasonable time, never wait indefinitely.
- Architectural decisions or tricky workarounds: Fable 5.2 (high effort) evaluates options and picks the route.

## Reuse and secrets
- Do not start from scratch what already exists in Logos repos or locally in /Users/aditya/Dev/Hackathons/field-study or /Users/aditya/Dev/Hackathons/logos-works.
- Logos-related git repos needed: clone into /Users/aditya/Dev/Hackathons/logos-works and use from there.
- Never read or copy wallet-homes or .env* secrets.

## Git
- Commit and push after each significant change (user adds the remote later; commit locally until then).
- NEVER add a Co-Authored-By line or any AI attribution to commits.

## Graph and UI
- After every major feature, launch a Haiku agent that runs `/graphify ./` to update the graph.
- UI changes: run /impeccable evaluation first, then implement. Direction for now: royal minimalism with royal abstract shapes and patterns.

## Originality and docs
- Originality: make our own architecture decisions based on our own solution. Other submissions such as jefdiesel/lez-program-registry may be read for ideas only; never copy their code, structure or text (it breaks the spirit of open source). Implement our own flavour, and note any borrowed idea in an ADR with our rationale.
- Docs location: all rough docs, notes, plans and scratch writing go in docs/ideation/ only (gitignored), so nothing unnecessary is pushed.
