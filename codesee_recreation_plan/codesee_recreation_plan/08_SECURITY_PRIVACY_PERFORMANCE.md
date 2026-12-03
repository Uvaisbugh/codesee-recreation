# 08 — Security, Privacy, Performance and Reliability

## Threat model

Treat the repository, filenames, source files, Git metadata, parser inputs and generated artefacts as untrusted.

Potential threats:
- path traversal;
- symlink escape;
- malicious or malformed source files;
- parser denial of service;
- memory exhaustion;
- shell injection;
- unsafe external editor invocation;
- Tauri IPC privilege escalation;
- SQLite corruption;
- accidental source-code transmission;
- secret leakage in logs or AI prompts;
- malicious Markdown/HTML rendering.

## Security requirements

### Filesystem
- Canonicalise and validate paths.
- Define explicit symlink-following policy.
- Enforce repository-root boundaries.
- Use safe file APIs and size limits.
- Do not follow ignored or excluded directories unexpectedly.
- Avoid writing into the analysed repository.

### Parsing
- Parse without executing source.
- Apply file size, nesting, time and memory limits where possible.
- Recover from malformed files.
- Support cancellation.
- Isolate risky parsing work if required by the host architecture.

### Git and process execution
- Prefer library APIs where practical.
- If invoking Git, use fixed executable plus argument arrays.
- Never concatenate user input into shell commands.
- Validate refs and paths.
- Do not execute hooks, build scripts or repository tasks.

### Desktop IPC
- Minimise Tauri capabilities.
- Validate every command argument.
- Do not expose unrestricted filesystem or shell APIs to the frontend.
- Keep secrets out of frontend logs and diagnostics.

### AI privacy
- AI disabled by default.
- Show provider and data-sharing explanation.
- Require explicit opt-in before sending repository context.
- Allow scope restrictions and redaction.
- Never send `.env`, private keys, tokens or configured secret paths.
- Record what context is sent without storing sensitive source text unnecessarily.

## Performance requirements

Benchmark before selecting numeric service-level targets.

Measure:
- repository scan duration;
- parse throughput by language;
- peak memory;
- snapshot write time;
- incremental re-index time;
- graph query latency;
- first-map render time;
- pan/zoom responsiveness;
- search latency.

Use at least three representative repository sizes and record hardware, OS, language mix, file count and benchmark procedure.

## Reliability

- indexing progress and cancellation;
- last-good snapshot retention;
- transactional snapshot publication;
- recovery after app crash;
- corruption detection and backup guidance;
- structured diagnostics;
- bounded retries;
- no silent data loss.

## Privacy acceptance

A network inspection test must confirm that opening and indexing a repository does not transmit source code or repository metadata unexpectedly. Optional integrations must be separately documented and consented to.
