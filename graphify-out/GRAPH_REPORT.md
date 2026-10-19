# Graph Report - syncflow-artifacts  (2026-10-19)

## Corpus Check
- 115 files · ~45,916 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .example 1, .conf 1)

## Summary
- 1097 nodes · 2018 edges · 63 communities (47 shown, 16 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 47 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1ad05906`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- stream_launcher.rs
- common/config.rs
- stream.rs
- artifacts_crud.rs
- dispatcher_launcher.rs
- .run_once
- artifact-socket.spec.ts
- redis/client.rs
- RoomRegistry
- [sessionId]/+page.svelte
- InProcessSessionQueue
- process_launcher.rs
- artifacts_ws.py
- Frontend Dev Tooling
- SyncFlowError
- types.ts
- WsConsole.svelte
- ws_artifacts.rs
- flowbite-svelte
- AppError
- tests/config.rs
- protocol.rs
- package.json
- ArtifactCard.svelte
- SessionCrud
- check-design.mjs
- keys.rs
- common/models.rs
- [sessionId]/+page.ts
- launcher/mod.rs
- NewSessionMessage
- scripts
- Query API server
- ClientError
- TranscriptArtifact
- Prepare ECS task definitions (per-role jq templating)
- HasArtifactMeta
- Artifact
- artifact-socket.ts
- SessionStatus
- Room Task
- Backend Rules
- compilerOptions
- Artifact (inference model datachannel message)
- ArtifactKind
- Docker README
- eslint.config.js
- SessionDetailsCard.svelte
- imports
- WsConsoleState
- Orchestrator
- session_listener.rs
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 52 edges
2. `AppError` - 51 edges
3. `flowbite-svelte` - 22 edges
4. `SyncFlowError` - 21 edges
5. `NewSessionMessage` - 21 edges
6. `SessionCrud` - 19 edges
7. `TranscriptArtifact` - 16 edges
8. `Artifact` - 16 edges
9. `AppState` - 15 edges
10. `InProcessSessionQueue` - 15 edges

## Surprising Connections (you probably didn't know these)
- `ECS service app-stream-worker (2 tasks)` --semantically_similar_to--> `ECS launch mode (Fargate, planned)`  [INFERRED] [semantically similar]
  .github/workflows/ecs-deploy.yaml → CLAUDE.md
- `RoomLauncher` --calls--> `Room Task`  [EXTRACTED]
  docs/architecture.png → CLAUDE.md
- `Room Task` --references--> `ArtifactHandler`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --calls--> `LiveKit Room`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --references--> `RoomRunner`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png

## Import Cycles
- 1-file cycle: `src/syncflow/session_listener.rs -> src/syncflow/session_listener.rs`
- 2-file cycle: `src/launcher/mod.rs -> src/syncflow/session_listener.rs -> src/launcher/mod.rs`
- 2-file cycle: `src/redis/client.rs -> src/redis/keys.rs -> src/redis/client.rs`

## Hyperedges (group relationships)
- **RoomLauncher launch modes** — docs_architecture_roomlauncher, dispatcherlauncher, processlauncher, streamlauncher, docs_architecture_ecs [EXTRACTED 1.00]
- **Stream mode session distribution (XADD/XREADGROUP)** — streamlauncher, docs_architecture_sessions_stream, docs_architecture_stream_worker, docs_architecture_session_status_flow [EXTRACTED 1.00]
- **Per-role ECS staging deployment from one image** — workflows_ecs_deploy_ecr_image, workflows_ecs_deploy_taskdef_json, workflows_ecs_deploy_app_http_service, workflows_ecs_deploy_app_orchestrator_service, workflows_ecs_deploy_app_stream_worker_service [EXTRACTED 1.00]
- **Design system layers** — web_docs_design_system_design_tokens, ref_flowbite_svelte, web_docs_design_system_ui_wrappers, web_docs_design_system_check_design, web_docs_design_system_design_route [EXTRACTED 1.00]
- **Launch modes behind RoomLauncher trait** — claude_room_launcher_trait, claude_dispatcher_mode, claude_process_mode, claude_stream_mode, claude_ecs_mode [EXTRACTED 1.00]
- **Session to Artifact ingest pipeline** — claude_rabbitmq_consumer, claude_listener_orchestrator, claude_room_task, claude_topic_subscription, claude_artifact, readme_participant_artifact_index [INFERRED 0.85]
- **Artifact ingest-to-query pipeline** — docs_architecture_livekit_room, claude_room_task, docs_architecture_redis, docs_architecture_query_api, docs_architecture_sveltekit_frontend [INFERRED 0.85]

## Communities (63 total, 16 thin omitted)

### Community 0 - "stream_launcher.rs"
Cohesion: 0.20
Nodes (6): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 1 - "common/config.rs"
Cohesion: 0.08
Nodes (23): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+15 more)

### Community 2 - "stream.rs"
Cohesion: 0.17
Nodes (11): ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage, test_ensure_group_creates_group() (+3 more)

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.12
Nodes (11): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range(), transcript() (+3 more)

### Community 4 - "dispatcher_launcher.rs"
Cohesion: 0.07
Nodes (14): DispatcherLauncher, DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, MockRoomRunner, MockTokenProvider, test_dispatcher_processes_sessions(), test_launch_enqueues_session(), LivekitRoomRunner (+6 more)

### Community 5 - ".run_once"
Cohesion: 0.20
Nodes (8): ConsumerExit, CancelledByUser, StreamEnded, SyncFlowSessionListener<L>, SyncFlowSessionListenerError, AMQP, Io, QueueNotDeclared

### Community 6 - "artifact-socket.spec.ts"
Cohesion: 0.16
Nodes (8): ArtifactSocket, artifactSocketUrl(), SocketLike, artifact, FakeSocket, request, setup(), ApiError

### Community 7 - "redis/client.rs"
Cohesion: 0.14
Nodes (9): RedisConfig, build_redis_url(), create_connection(), DEFAULT_TTL, RedisClient, test_put_json_indexed_and_get_entries_between(), test_put_json_indexed_rejects_cross_slot_keys(), test_redis_client_new() (+1 more)

### Community 8 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "[sessionId]/+page.svelte"
Cohesion: 0.12
Nodes (22): queryArtifacts(), artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props (+14 more)

### Community 10 - "InProcessSessionQueue"
Cohesion: 0.14
Nodes (8): Claim, ClaimToken, InProcess, InProcessSessionQueue, QueueError, Backend, Closed, SessionQueue

### Community 11 - "process_launcher.rs"
Cohesion: 0.12
Nodes (8): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "artifacts_ws.py"
Cohesion: 0.06
Nodes (18): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Error reply, Following a live session (+10 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "SyncFlowError"
Cohesion: 0.05
Nodes (20): SyncFlowConfig, NewSyncFlowSession, jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC, deregister_device() (+12 more)

### Community 15 - "types.ts"
Cohesion: 0.18
Nodes (10): ArtifactKind, BaseArtifact, SessionDetails, SessionParticipant, SessionRecord, SessionStatus, TranscriptArtifact, WordInfo (+2 more)

### Community 16 - "WsConsole.svelte"
Cohesion: 0.12
Nodes (14): burst, burstInput, delayError, delayInput, delayMs, endDate, isOpen, participantId (+6 more)

### Community 17 - "ws_artifacts.rs"
Cohesion: 0.06
Nodes (24): AppState, router(), run_server(), dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop() (+16 more)

### Community 18 - "flowbite-svelte"
Cohesion: 0.05
Nodes (40): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte, flowbite-svelte-icons (+32 more)

### Community 19 - "AppError"
Cohesion: 0.13
Nodes (12): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, Queue (+4 more)

### Community 20 - "tests/config.rs"
Cohesion: 0.21
Nodes (9): defaults_apply_without_optional_sections(), device_comments_default_and_override(), logging_section_is_read(), parse(), partial_logging_section_uses_defaults(), participant_identity_default_and_override(), ROOT, TABLES (+1 more)

### Community 21 - "protocol.rs"
Cohesion: 0.05
Nodes (30): ArtifactRequest, fetch_artifacts(), query_artifacts(), health(), health_returns_ok(), MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis() (+22 more)

### Community 22 - "package.json"
Cohesion: 0.12
Nodes (17): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/adapter-static, @sveltejs/kit, @sveltejs/vite-plugin-svelte (+9 more)

### Community 23 - "ArtifactCard.svelte"
Cohesion: 0.12
Nodes (11): svelte, { artifact }, isTranscript, Props, { artifact }, Props, renderers, { artifact } (+3 more)

### Community 24 - "SessionCrud"
Cohesion: 0.22
Nodes (5): crud(), queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "keys.rs"
Cohesion: 0.19
Nodes (7): artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag(), session_tag(), SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY

### Community 28 - "[sessionId]/+page.ts"
Cohesion: 0.19
Nodes (8): apiGet(), getSessionDetails(), listSessions(), load(), csr, load(), prerender, prerender

### Community 29 - "launcher/mod.rs"
Cohesion: 0.14
Nodes (7): ECS Launcher (planned), LaunchResult, RoomLauncher, SessionOutcome, Canceled, Ended, Failed

### Community 30 - "NewSessionMessage"
Cohesion: 0.15
Nodes (4): TrackedLauncher, TrackedLauncher<L>, ClonableNewSessionMessage, NewSessionMessage

### Community 31 - "scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "Query API server"
Cohesion: 0.25
Nodes (5): Query API server, APP__ env var config override, HTTP query API (/api/sessions, /api/artifacts), ECS service app-http (server, 2 tasks), CONFIG_TOML secret injection

### Community 33 - "ClientError"
Cohesion: 0.22
Nodes (4): ClientError, CrossSlot, InvalidKeyComponent, Redis

### Community 35 - "Prepare ECS task definitions (per-role jq templating)"
Cohesion: 0.12
Nodes (18): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Listener Orchestrator, Process launch mode (subprocess room), RabbitMQ session consumer, Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand (+10 more)

### Community 37 - "Artifact"
Cohesion: 0.25
Nodes (3): Artifact, Transcript, BaseArtifact

### Community 38 - "artifact-socket.ts"
Cohesion: 0.42
Nodes (7): ArtifactSocketOptions, Pending, SentRequest, SocketStatus, Artifact, ArtifactRequest, PacketEntry

### Community 39 - "SessionStatus"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 40 - "Room Task"
Cohesion: 0.16
Nodes (15): Room Task, Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), Syncflow Artifacts Architecture Diagram, LiveKit Room, Query API (Axum), Redis (+7 more)

### Community 41 - "Backend Rules"
Cohesion: 0.20
Nodes (6): Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw, Session (SyncFlow session / LiveKit room), NSF Grant DRL-2112635, SyncFlow (oele-isis-vanderbilt)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "Artifact (inference model datachannel message)"
Cohesion: 0.40
Nodes (3): Artifact (inference model datachannel message), ElastiCache Serverless / cluster-mode Redis, Per-participant artifact ZSET index

### Community 44 - "ArtifactKind"
Cohesion: 0.29
Nodes (3): init(), ArtifactKind, Transcript

### Community 45 - "Docker README"
Cohesion: 0.39
Nodes (7): x-syncflow-base anchor, Docker README, config.dev.toml mount, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC, redis.conf template (ACL, AOF), RedisInsight

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "SessionDetailsCard.svelte"
Cohesion: 0.21
Nodes (7): vitest, formatDuration(), formatTimestamp(), isActiveSession(), Props, { sessionId, details }, greet()

### Community 55 - "Orchestrator"
Cohesion: 0.47
Nodes (6): Launcher Select, Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 58 - "session_listener.rs"
Cohesion: 0.14
Nodes (7): SessionNotificationBinding, launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), MockLauncher, session_message_is_launched(), SyncFlowSessionListener

## Knowledge Gaps
- **238 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `Artifacts`, `Error` (+233 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 425 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Sending and receiving independently` connect `artifacts_ws.py` to `artifact-socket.spec.ts`?**
  _High betweenness centrality (0.344) - this node is a cross-community bridge._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _238 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08232118758434548 - nodes in this community are weakly interconnected._
- **Why does `AppError` connect `AppError` to `stream_launcher.rs`, `ClientError`, `artifacts_crud.rs`, `dispatcher_launcher.rs`, `InProcessSessionQueue`, `process_launcher.rs`, `ArtifactKind`, `SyncFlowError`, `ws_artifacts.rs`, `protocol.rs`, `session_listener.rs`, `launcher/mod.rs`, `NewSessionMessage`?**
  _High betweenness centrality (0.258) - this node is a cross-community bridge._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12315270935960591 - nodes in this community are weakly interconnected._
- **Should `dispatcher_launcher.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06767676767676768 - nodes in this community are weakly interconnected._
- **Should `redis/client.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13538461538461538 - nodes in this community are weakly interconnected._