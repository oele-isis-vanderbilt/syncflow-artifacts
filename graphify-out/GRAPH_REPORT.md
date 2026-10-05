# Graph Report - syncflow-artifacts  (2026-10-05)

## Corpus Check
- 105 files · ~35,111 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 858 nodes · 1358 edges · 66 communities (55 shown, 11 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 6 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `43ab1fe6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- [[_COMMUNITY_Community 0|Community 0]]
- [[_COMMUNITY_Community 1|Community 1]]
- [[_COMMUNITY_Community 2|Community 2]]
- [[_COMMUNITY_Community 3|Community 3]]
- [[_COMMUNITY_Community 4|Community 4]]
- [[_COMMUNITY_Community 5|Community 5]]
- [[_COMMUNITY_Community 6|Community 6]]
- [[_COMMUNITY_Community 7|Community 7]]
- [[_COMMUNITY_Community 8|Community 8]]
- [[_COMMUNITY_Community 9|Community 9]]
- [[_COMMUNITY_Community 10|Community 10]]
- [[_COMMUNITY_Community 11|Community 11]]
- [[_COMMUNITY_Community 12|Community 12]]
- [[_COMMUNITY_Community 13|Community 13]]
- [[_COMMUNITY_Community 14|Community 14]]
- [[_COMMUNITY_Community 15|Community 15]]
- [[_COMMUNITY_Community 16|Community 16]]
- [[_COMMUNITY_Community 17|Community 17]]
- [[_COMMUNITY_Community 18|Community 18]]
- [[_COMMUNITY_Community 19|Community 19]]
- [[_COMMUNITY_Community 20|Community 20]]
- [[_COMMUNITY_Community 21|Community 21]]
- [[_COMMUNITY_Community 22|Community 22]]
- [[_COMMUNITY_Community 23|Community 23]]
- [[_COMMUNITY_Community 24|Community 24]]
- [[_COMMUNITY_Community 25|Community 25]]
- [[_COMMUNITY_Community 26|Community 26]]
- [[_COMMUNITY_Community 27|Community 27]]
- [[_COMMUNITY_Community 28|Community 28]]
- [[_COMMUNITY_Community 29|Community 29]]
- [[_COMMUNITY_Community 30|Community 30]]
- [[_COMMUNITY_Community 31|Community 31]]
- [[_COMMUNITY_Community 32|Community 32]]
- [[_COMMUNITY_Community 33|Community 33]]
- [[_COMMUNITY_Community 34|Community 34]]
- [[_COMMUNITY_Community 35|Community 35]]
- [[_COMMUNITY_Community 36|Community 36]]
- [[_COMMUNITY_Community 37|Community 37]]
- [[_COMMUNITY_Community 38|Community 38]]
- [[_COMMUNITY_Community 39|Community 39]]
- [[_COMMUNITY_Community 40|Community 40]]
- [[_COMMUNITY_Community 42|Community 42]]
- [[_COMMUNITY_Community 43|Community 43]]
- [[_COMMUNITY_Community 56|Community 56]]
- [[_COMMUNITY_Community 57|Community 57]]
- [[_COMMUNITY_Community 58|Community 58]]
- [[_COMMUNITY_Community 59|Community 59]]
- [[_COMMUNITY_Community 60|Community 60]]
- [[_COMMUNITY_Community 61|Community 61]]
- [[_COMMUNITY_Community 62|Community 62]]
- [[_COMMUNITY_Community 63|Community 63]]
- [[_COMMUNITY_Community 64|Community 64]]
- [[_COMMUNITY_Community 65|Community 65]]

## God Nodes (most connected - your core abstractions)
1. `TranscriptArtifact` - 17 edges
2. `String` - 16 edges
3. `StreamLauncher` - 16 edges
4. `RedisClient` - 15 edges
5. `ClientError` - 15 edges
6. `InProcessSessionQueue` - 14 edges
7. `ClientError` - 14 edges
8. `SessionStream` - 14 edges
9. `Result` - 14 edges
10. `SessionCrud` - 13 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `run_server()`  [INFERRED]
  src/main.rs → src/api/mod.rs
- `get_session_details_syncflow()` --calls--> `get_session_details()`  [INFERRED]
  src/api/sessions.rs → src/syncflow/client.rs
- `load()` --calls--> `listSessions()`  [INFERRED]
  web/src/routes/+page.ts → web/src/lib/api/client.ts
- `load()` --calls--> `getSessionDetails()`  [INFERRED]
  web/src/routes/[sessionId]/+page.ts → web/src/lib/api/client.ts

## Import Cycles
- 1-file cycle: `src/common/models.rs -> src/common/models.rs`
- 1-file cycle: `src/api/mod.rs -> src/api/mod.rs`
- 1-file cycle: `src/main.rs -> src/main.rs`
- 1-file cycle: `src/redis/client.rs -> src/redis/client.rs`
- 1-file cycle: `src/common/artifacts_crud.rs -> src/common/artifacts_crud.rs`
- 1-file cycle: `src/common/queue.rs -> src/common/queue.rs`
- 1-file cycle: `src/common/logging.rs -> src/common/logging.rs`
- 1-file cycle: `src/livekit/room_runner.rs -> src/livekit/room_runner.rs`
- 1-file cycle: `src/common/session_crud.rs -> src/common/session_crud.rs`
- 1-file cycle: `src/dispatcher.rs -> src/dispatcher.rs`
- 1-file cycle: `src/launcher/dispatcher_launcher.rs -> src/launcher/dispatcher_launcher.rs`
- 1-file cycle: `src/launcher/process_launcher.rs -> src/launcher/process_launcher.rs`
- 1-file cycle: `src/launcher/stream_launcher.rs -> src/launcher/stream_launcher.rs`
- 1-file cycle: `src/launcher/tracked_launcher.rs -> src/launcher/tracked_launcher.rs`
- 1-file cycle: `src/livekit/room_registry.rs -> src/livekit/room_registry.rs`
- 1-file cycle: `src/orchestrator.rs -> src/orchestrator.rs`
- 1-file cycle: `src/redis/stream.rs -> src/redis/stream.rs`
- 1-file cycle: `src/syncflow/client.rs -> src/syncflow/client.rs`
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`

## Communities (66 total, 11 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.07
Nodes (27): init(), Artifact, ArtifactKind, BaseArtifact, Claim, ClaimToken, HasArtifactMeta, NewSyncFlowSession (+19 more)

### Community 1 - "Community 1"
Cohesion: 0.05
Nodes (42): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte-icons, globals (+34 more)

### Community 2 - "Community 2"
Cohesion: 0.10
Nodes (28): AtomicUsize, Connection, AppError, Arc, CancellationToken, From, L, LaunchResult (+20 more)

### Community 3 - "Community 3"
Cohesion: 0.08
Nodes (32): Dispatcher, InProcessSessionQueue, DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, MockRoomRunner, MockTokenProvider, test_dispatcher_processes_sessions() (+24 more)

### Community 4 - "Community 4"
Cohesion: 0.07
Nodes (32): ArtifactsCrudError, Claim, ArtifactHandler, RedisArtifactHandler, InProcessSessionQueue, QueueError, SessionQueue, Future (+24 more)

### Community 5 - "Community 5"
Cohesion: 0.10
Nodes (18): ApiError, apiGet(), getSessionDetails(), listSessions(), newestFirst(), Artifact, ArtifactKind, ArtifactRequest (+10 more)

### Community 6 - "Community 6"
Cohesion: 0.13
Nodes (32): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_device_comments(), default_log_format() (+24 more)

### Community 7 - "Community 7"
Cohesion: 0.11
Nodes (26): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm() (+18 more)

### Community 8 - "Community 8"
Cohesion: 0.16
Nodes (20): ConnectionManager, FnOnce, build_redis_url(), ClientError, create_connection(), enc(), RedisClient, test_put_and_get_json_with_zset() (+12 more)

### Community 9 - "Community 9"
Cohesion: 0.14
Nodes (21): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config(), SessionStream, AppError (+13 more)

### Community 10 - "Community 10"
Cohesion: 0.23
Nodes (17): ClaimedSession, create_test_client(), SessionStream, StreamDiagnostics, StreamSessionMessage, test_ensure_group_creates_group(), test_pending_count(), test_publish_and_claim() (+9 more)

### Community 11 - "Community 11"
Cohesion: 0.12
Nodes (25): get_session_details_syncflow(), list_sessions(), Path, SessionDetails, AppError, AppState, Json, Result (+17 more)

### Community 12 - "Community 12"
Cohesion: 0.13
Nodes (19): ./ArtifactCard.svelte, #lib/features/artifacts/ArtifactList.svelte, #lib/features/artifacts/ArtifactQueryForm.svelte, #lib/api/client, #lib/api/types, #lib/assets/favicon.svg, ./artifact-utils, ./session-utils (+11 more)

### Community 13 - "Community 13"
Cohesion: 0.15
Nodes (17): OrchestratorConfig, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), AppConfig, AppError, Arc (+9 more)

### Community 14 - "Community 14"
Cohesion: 0.20
Nodes (11): SessionCrud, SessionStatus, Arc, ClientError, Mutex, Option, RedisClient, Result (+3 more)

### Community 15 - "Community 15"
Cohesion: 0.13
Nodes (14): TrackedLauncher, TrackedLauncher<L>, AppError, Arc, CancellationToken, L, LaunchResult, NewSessionMessage (+6 more)

### Community 16 - "Community 16"
Cohesion: 0.20
Nodes (11): DashMap, Drop, RoomGuard, RoomHandle, RoomRegistry, OwnedSemaphorePermit, SessionId, Arc (+3 more)

### Community 17 - "Community 17"
Cohesion: 0.19
Nodes (12): normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, Serialize, SessionParticipant, SessionParticipantResponse, From, Option (+4 more)

### Community 18 - "Community 18"
Cohesion: 0.20
Nodes (11): ArtifactsCrud, ArtifactsCrudError, Arc, Artifact, Mutex, Option, RedisClient, Result (+3 more)

### Community 19 - "Community 19"
Cohesion: 0.18
Nodes (12): LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, RoomRunner, CancellationToken, H, NewSyncFlowSession, Self (+4 more)

### Community 20 - "Community 20"
Cohesion: 0.21
Nodes (12): AppState, run_server(), SocketAddr, ArtifactsCrud, Error, ProjectClient, Result, SessionCrud (+4 more)

### Community 21 - "Community 21"
Cohesion: 0.22
Nodes (10): Q, RoomRegistry, Dispatcher, Dispatcher<Q, R>, Arc, CancellationToken, R, Self (+2 more)

### Community 22 - "Community 22"
Cohesion: 0.17
Nodes (12): ArtifactRequest, query_artifacts(), Deserialize, AppError, AppState, Artifact, Json, Option (+4 more)

### Community 23 - "Community 23"
Cohesion: 0.15
Nodes (8): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, WEB_ROOT

### Community 24 - "Community 24"
Cohesion: 0.22
Nodes (9): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), AppConfig, ConfigError (+1 more)

### Community 25 - "Community 25"
Cohesion: 0.20
Nodes (5): IntoResponse, Response, AppError, server_errors_hide_details(), StatusCode

### Community 26 - "Community 26"
Cohesion: 0.20
Nodes (9): Accessibility, Color, Components, Design system, Layers, Spacing & layout, Typography, What the checker blocks (+1 more)

### Community 27 - "Community 27"
Cohesion: 0.20
Nodes (9): Acknowledgments, API, Configuration, Development, Features, License, Project Layout, Quick Start (+1 more)

### Community 28 - "Community 28"
Cohesion: 0.20
Nodes (9): Binary, Commands, graphify, How it works, Layout, Rules, Stream Mode Architecture, Syncflow Artifacts (+1 more)

### Community 29 - "Community 29"
Cohesion: 0.22
Nodes (8): compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include, #lib

### Community 30 - "Community 30"
Cohesion: 0.25
Nodes (7): Async and tasks, Documentation, Errors, External systems, Logging, Style, Testing

### Community 31 - "Community 31"
Cohesion: 0.29
Nodes (6): Commands (run from `web/`), Data, Frontend (web/), General, Project conventions, Svelte 5

### Community 32 - "Community 32"
Cohesion: 0.29
Nodes (6): API Types, Development, Project Structure, Scripts, Stack, SyncFlow Artifacts Web UI

### Community 33 - "Community 33"
Cohesion: 0.40
Nodes (4): permissions, allow, ask, deny

### Community 34 - "Community 34"
Cohesion: 0.50
Nodes (4): generate_worker_id(), run(), AppConfig, String

### Community 35 - "Community 35"
Cohesion: 0.50
Nodes (3): hooks, PostToolUse, PreToolUse

### Community 56 - "Community 56"
Cohesion: 0.08
Nodes (23): For /graphify add and --watch, For /graphify query, For the commit hook and native CLAUDE.md integration, For --update and --cluster-only, /graphify, Honesty Rules, Interpreter guard for subcommands, Part A - Structural extraction for code files (+15 more)

### Community 57 - "Community 57"
Cohesion: 0.25
Nodes (7): graphify reference: extra exports and benchmark, Step 6b - Wiki (only if --wiki flag), Step 7 - Neo4j export (only if --neo4j or --neo4j-push flag), Step 7b - SVG export (only if --svg flag), Step 7c - GraphML export (only if --graphml flag), Step 7d - MCP server (only if --mcp flag), Step 8 - Token reduction benchmark (only if total_words > 5000)

### Community 58 - "Community 58"
Cohesion: 0.33
Nodes (5): For /graphify explain, For /graphify path, graphify reference: query, path, explain, Step 0 — Constrained query expansion (REQUIRED before traversal), Step 1 — Traversal

### Community 59 - "Community 59"
Cohesion: 0.50
Nodes (3): For /graphify add, For --watch, graphify reference: add a URL and watch a folder

### Community 60 - "Community 60"
Cohesion: 0.50
Nodes (3): For git commit hook, For native CLAUDE.md integration, graphify reference: commit hook and native CLAUDE.md integration

### Community 61 - "Community 61"
Cohesion: 0.50
Nodes (3): For --cluster-only, For --update (incremental re-extraction), graphify reference: incremental update and cluster-only

## Knowledge Gaps
- **259 isolated node(s):** `PostToolUse`, `PreToolUse`, `allow`, `deny`, `ask` (+254 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `devDependencies` connect `Community 1` to `Community 12`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
- **Why does `Deserialize` connect `Community 22` to `Community 0`, `Community 6`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Why does `flowbite-svelte` connect `Community 12` to `Community 1`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **What connects `PostToolUse`, `PreToolUse`, `allow` to the rest of the system?**
  _259 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.07171717171717172 - nodes in this community are weakly interconnected._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.045454545454545456 - nodes in this community are weakly interconnected._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.09745293466223699 - nodes in this community are weakly interconnected._