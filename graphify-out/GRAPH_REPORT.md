# Graph Report - syncflow-artifacts  (2026-10-27)

## Corpus Check
- 180 files · ~69,804 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 16 file(s) not represented in the graph (top: (none) 8, .example 2, .toml 2)

## Summary
- 1823 nodes · 3654 edges · 102 communities (72 shown, 30 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 149 edges (avg confidence: 0.91)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a3dc99e7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- stream_launcher.rs
- common/config.rs
- stream.rs
- artifacts_crud.rs
- launcher/mod.rs
- artifact-socket.ts
- redis/client.rs
- RoomRegistry
- WsConsole.svelte
- InProcessSessionQueue
- process_launcher.rs
- ArtifactsListener
- Frontend Dev Tooling
- session_listener.rs
- types.ts
- handlers.py
- ws/mod.rs
- flowbite-svelte
- monitor_ws.rs
- crate
- event.rs
- package.json
- ArtifactCard.svelte
- SessionCrud
- check-design.mjs
- keys.rs
- common/models.rs
- [sessionId]/+page.ts
- MonitorHub
- NewSessionMessage
- scripts
- transcripts.rs
- ClientError
- TranscriptArtifact
- Prepare ECS task definitions (per-role jq templating)
- HasArtifactMeta
- Artifact
- test_edge.py
- SessionStatus
- Room Task
- Design System Guide
- compilerOptions
- monitor.py
- ArtifactKind
- timeline.ts
- eslint.config.js
- AppState
- room_runner.rs
- SyncFlow Artifacts
- Orchestrator
- AppError
- DispatcherLauncher<R, T>
- cli.py
- BaseArtifact
- monitor-socket.spec.ts
- WsConsoleState
- build_parser
- monitor.rs
- prettier.config.js
- +layout.ts
- app.d.ts
- Svelte Logo Favicon
- .claude/CLAUDE.md (graphify skill pointer)
- CLAUDE.md project instructions
- syncflow-artifacts
- MonitorFollower
- greet.spec.ts
- src/error.rs
- asyncio
- llm.py
- ArtifactQueryForm.svelte
- super
- MirrorError
- SyncFlowError
- MonitorPanel.svelte
- SyncFlow Artifacts Mirror (Python)
- SyncFlowSessionSource
- main
- orchestrator.rs
- SyncFlowConfig
- build_discourse
- dispatcher_launcher.rs
- .run_once
- Launch mode
- Backend Rules
- Test data
- SessionQueue
- docker-compose.service-dev.yaml
- query_artifacts
- python.md
- syncflow-artifacts-mirror
- SyncFlow Artifacts Mirror
- Querying it

## God Nodes (most connected - your core abstractions)
1. `ClientError` - 64 edges
2. `AppError` - 58 edges
3. `MirrorError` - 39 edges
4. `flowbite-svelte` - 30 edges
5. `QueryService` - 27 edges
6. `RedisClient` - 23 edges
7. `AppState` - 22 edges
8. `SyncFlowError` - 21 edges
9. `NewSessionMessage` - 21 edges
10. `MonitorFollower` - 21 edges

## Surprising Connections (you probably didn't know these)
- `Query traffic mirroring` --references--> `event()`  [INFERRED]
  README.md → web/src/lib/features/monitor/timeline.spec.ts
- `Design System Rules` --references--> `flowbite-svelte`  [EXTRACTED]
  .claude/rules/design-system.md → web/package.json
- `ECS service app-stream-worker (2 tasks)` --semantically_similar_to--> `ECS launch mode (Fargate, planned)`  [INFERRED] [semantically similar]
  .github/workflows/ecs-deploy.yaml → CLAUDE.md
- `Room Task` --references--> `ArtifactHandler`  [EXTRACTED]
  CLAUDE.md → docs/architecture.png
- `Room Task` --calls--> `LiveKit Room`  [EXTRACTED]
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
- **Artifact ingest-to-query pipeline** — docs_architecture_livekit_room, claude_room_task, docs_architecture_redis, docs_architecture_query_api, docs_architecture_sveltekit_frontend [INFERRED 0.85]

## Communities (102 total, 30 thin omitted)

### Community 0 - "stream_launcher.rs"
Cohesion: 0.17
Nodes (6): create_test_client(), StreamLauncher, test_launch_publishes_to_stream(), test_launch_records_queued_status(), test_launch_skips_duplicate_active_session(), test_stream_config()

### Community 1 - "common/config.rs"
Cohesion: 0.07
Nodes (31): AppConfig, default_active_sessions_polling_backoff(), default_active_sessions_polling_interval(), default_active_sessions_polling_jitter(), default_block_timeout(), default_consumer_group(), default_log_format(), default_log_level() (+23 more)

### Community 2 - "stream.rs"
Cohesion: 0.21
Nodes (12): StreamConfig, ClaimedSession, create_test_client(), DEFAULT_CONSUMER_GROUP, DEFAULT_STREAM_KEY, SessionStream, StreamDiagnostics, StreamSessionMessage (+4 more)

### Community 3 - "artifacts_crud.rs"
Cohesion: 0.08
Nodes (21): ArtifactsCrud, ArtifactsCrudError, MissingField, RedisClient, crud(), falls_back_to_timestamp_utc_when_track_start_missing(), rejects_session_id_that_breaks_hash_tag(), stores_and_reads_artifacts_by_time_range() (+13 more)

### Community 5 - "launcher/mod.rs"
Cohesion: 0.17
Nodes (6): LaunchResult, RoomLauncher, SessionOutcome, Canceled, Ended, Failed

### Community 6 - "artifact-socket.ts"
Cohesion: 0.12
Nodes (17): Sending and receiving independently, ArtifactSocket, ArtifactSocketOptions, artifactSocketUrl(), Pending, SentRequest, artifact, FakeSocket (+9 more)

### Community 7 - "redis/client.rs"
Cohesion: 0.14
Nodes (13): RedisConfig, build_redis_url(), create_connection(), DEFAULT_TTL, KeyTtl, Default, Persist, Seconds (+5 more)

### Community 8 - "RoomRegistry"
Cohesion: 0.12
Nodes (5): Dispatcher, Dispatcher<Q, R>, RoomGuard, RoomHandle, RoomRegistry

### Community 9 - "WsConsole.svelte"
Cohesion: 0.07
Nodes (35): queryArtifacts(), artifactsFilename(), downloadJson(), filenameSafe(), formatBound(), newestFirst(), { artifacts, isLoading, error, hasQueried, ondownload }, Props (+27 more)

### Community 10 - "InProcessSessionQueue"
Cohesion: 0.16
Nodes (7): Claim, ClaimToken, InProcess, InProcessSessionQueue, QueueError, Backend, Closed

### Community 11 - "process_launcher.rs"
Cohesion: 0.12
Nodes (8): MockTokenProvider, ProcessLauncher, ProcessLauncher<T>, send_sigterm(), test_from_current_exe(), test_launch_and_track(), test_new_creates_launcher(), test_shutdown_sends_sigterm()

### Community 12 - "ArtifactsListener"
Cohesion: 0.06
Nodes (19): ArtifactsListener, main(), on_recv_message(), send_queries(), QuerySender, ws_url(), Closing the connection, Error reply (+11 more)

### Community 13 - "Frontend Dev Tooling"
Cohesion: 0.08
Nodes (24): devDependencies, eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, flowbite, flowbite-svelte, flowbite-svelte-icons (+16 more)

### Community 14 - "session_listener.rs"
Cohesion: 0.14
Nodes (7): SessionNotificationBinding, launch_failure_is_logged_but_continues(), listener(), malformed_message_is_skipped(), MockLauncher, session_message_is_launched(), SyncFlowSessionListener

### Community 15 - "types.ts"
Cohesion: 0.14
Nodes (13): ApiEvent, ArtifactKind, BaseArtifact, RequestOrigin, SessionDetails, SessionParticipant, SessionRecord, SessionStatus (+5 more)

### Community 16 - "handlers.py"
Cohesion: 0.07
Nodes (15): Layout (`src/syncflow_artifacts_mirror/`), EdgeCallError, describe(), JsonlHandler, JsonlWriter, LlmHandler, PrintHandler, ApiEvent (+7 more)

### Community 17 - "ws/mod.rs"
Cohesion: 0.19
Nodes (8): dispatch_loop(), effective_delay(), handle_socket(), QueuedRequest, read_loop(), reply(), run_job(), write_loop()

### Community 18 - "flowbite-svelte"
Cohesion: 0.08
Nodes (26): flowbite-svelte, vitest, color, colorMap, Props, { status }, formatDuration(), formatTimestamp() (+18 more)

### Community 19 - "monitor_ws.rs"
Cohesion: 0.06
Nodes (35): await_shutdown(), main(), run(), generate_worker_id(), run(), assert_quiet(), clients_of_one_session_share_a_follower_per_replica(), CONFIG_FIXTURE (+27 more)

### Community 20 - "crate"
Cohesion: 0.27
Nodes (5): get_latest_session(), get_session_details_syncflow(), LATEST_SESSION_CACHE_CONTROL, list_sessions(), Json

### Community 21 - "event.rs"
Cohesion: 0.06
Nodes (27): MILLIS_PER_SEC, NANOS_PER_MILLI, normalizes_timestamps_to_millis(), SessionDetails, SessionParticipant, delay_is_optional(), ID, invalid_frame_keeps_packet_id_when_readable() (+19 more)

### Community 22 - "package.json"
Cohesion: 0.10
Nodes (19): flowbite, prettier, prettier-plugin-svelte, prettier-plugin-tailwindcss, svelte-check, @sveltejs/adapter-static, @sveltejs/kit, @sveltejs/vite-plugin-svelte (+11 more)

### Community 23 - "ArtifactCard.svelte"
Cohesion: 0.12
Nodes (11): svelte, { artifact }, isTranscript, Props, { artifact }, Props, renderers, { artifact } (+3 more)

### Community 24 - "SessionCrud"
Cohesion: 0.18
Nodes (7): crud(), latest_active_session_is_newest_with_a_record(), LATEST_SESSION_CANDIDATES, queued_session_is_listed_and_stopped_session_leaves_active(), record(), rejects_session_id_that_breaks_hash_tag(), SessionCrud

### Community 25 - "check-design.mjs"
Cohesion: 0.13
Nodes (9): args, FOREIGN, RULES, SCAN_EXT, SKIP, SRC_DIR, violations, walk() (+1 more)

### Community 26 - "keys.rs"
Cohesion: 0.19
Nodes (8): api_events_key(), artifact_index_key(), artifact_key(), session_key(), session_keys_share_one_hash_tag(), session_tag(), SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY

### Community 28 - "[sessionId]/+page.ts"
Cohesion: 0.18
Nodes (6): getSessionDetails(), prerender, csr, load(), prerender, prerender

### Community 29 - "MonitorHub"
Cohesion: 0.06
Nodes (20): MonitorConfig, MAX_BACKOFF, MIN_BACKOFF, parse_event(), READ_COUNT, READ_TIMEOUT_MARGIN, rebuild(), run() (+12 more)

### Community 30 - "NewSessionMessage"
Cohesion: 0.16
Nodes (4): TrackedLauncher, TrackedLauncher<L>, ClonableNewSessionMessage, NewSessionMessage

### Community 31 - "scripts"
Cohesion: 0.15
Nodes (13): scripts, build, check, check:design, check:watch, dev, format, lint (+5 more)

### Community 32 - "transcripts.rs"
Cohesion: 0.10
Nodes (29): args(), ARTIFACTS_PER_PARTICIPANT, DEFAULT_RNG_SEED, DEFAULT_SESSION_ID, DEFAULT_START, defaults_match_test_session(), parse_args(), parse_start() (+21 more)

### Community 33 - "ClientError"
Cohesion: 0.15
Nodes (5): ClientError, CrossSlot, InvalidKeyComponent, Redis, RedisClient

### Community 35 - "Prepare ECS task definitions (per-role jq templating)"
Cohesion: 0.20
Nodes (12): Listener Orchestrator, RabbitMQ session consumer, ECS Deploy Workflow (staging), ECS service app-http (server, 2 tasks), ECS service app-orchestrator (1 task), AWS OIDC role assumption, build-and-deploy job, CONFIG_TOML secret injection (+4 more)

### Community 38 - "test_edge.py"
Cohesion: 0.10
Nodes (16): EdgeServer, _per_server(), _split(), validate_edge_servers(), FakeClient, make_pool(), test_failure_names_the_server(), test_handler_spreads_batch_and_keeps_order() (+8 more)

### Community 39 - "SessionStatus"
Cohesion: 0.25
Nodes (8): SessionRecord, SessionStatus, Failed, Launched, Launching, Queued, Running, Stopped

### Community 40 - "Room Task"
Cohesion: 0.15
Nodes (16): Room Task, Session (SyncFlow session / LiveKit room), Topic subscription, ArtifactHandler, Binary Modes (server, orchestrator, room, stream-worker), Syncflow Artifacts Architecture Diagram, LiveKit Room, Query API (Axum) (+8 more)

### Community 41 - "Design System Guide"
Cohesion: 0.18
Nodes (16): Design System Rules, Frontend Rules, API client (#lib/api/client.ts), API types (#lib/api/types.ts), SvelteKit static SPA (web/build), ui-component Skill, flowbite-svelte-icons, Design System Guide (+8 more)

### Community 42 - "compilerOptions"
Cohesion: 0.20
Nodes (9): $app/tsconfig, compilerOptions, baseUrl, ignoreDeprecations, paths, strict, extends, include (+1 more)

### Community 43 - "monitor.py"
Cohesion: 0.16
Nodes (4): FakeLlm, test_jsonl_handler_keeps_raw_events(), test_llm_handler_writes_one_result_per_event(), test_print_handler_omits_transcript_text()

### Community 45 - "timeline.ts"
Cohesion: 0.09
Nodes (25): MonitorState, { layout, selectedId, onselect, onstep }, Props, appendCapped(), clientKey(), clientLabel(), countClients(), Dot (+17 more)

### Community 46 - "eslint.config.js"
Cohesion: 0.22
Nodes (7): eslint, eslint-config-prettier, @eslint/js, eslint-plugin-svelte, globals, typescript-eslint, gitignorePath

### Community 47 - "AppState"
Cohesion: 0.17
Nodes (5): AppState, router(), run_server(), ClientIp, ws_handler()

### Community 48 - "room_runner.rs"
Cohesion: 0.13
Nodes (8): MockRoomRunner, LivekitRoomRunner, LivekitRoomRunner<H>, RoomOutcome, Canceled, Ended, Failed, RoomRunner

### Community 49 - "SyncFlow Artifacts"
Cohesion: 0.14
Nodes (14): Acknowledgments, API, Configuration, Development, Features, Following the latest session, License, Project Layout (+6 more)

### Community 50 - "Orchestrator"
Cohesion: 0.24
Nodes (7): ECS Launcher (planned), Launcher Select, Orchestrator, RabbitMQ (Sessions), Session Listener, SyncFlow API, Token Provider

### Community 51 - "AppError"
Cohesion: 0.11
Nodes (15): AppError, Artifacts, Config, InvalidWsMessage, Io, Launch, Logging, MonitorDisabled (+7 more)

### Community 52 - "DispatcherLauncher<R, T>"
Cohesion: 0.22
Nodes (4): DispatcherLauncher<LivekitRoomRunner<H>, T>, DispatcherLauncher<R, T>, test_dispatcher_processes_sessions(), test_launch_enqueues_session()

### Community 53 - "cli.py"
Cohesion: 0.06
Nodes (19): cmd_run(), cmd_sessions_latest(), cmd_sessions_list(), cmd_sessions_wait(), cmd_tasks_show(), _print_json(), _run(), _source() (+11 more)

### Community 55 - "monitor-socket.spec.ts"
Cohesion: 0.20
Nodes (9): SocketLike, SocketStatus, MonitorMessage, MonitorSocket, MonitorSocketOptions, monitorSocketUrl(), parseMonitorFrame(), FakeSocket (+1 more)

### Community 57 - "build_parser"
Cohesion: 0.12
Nodes (12): _add_task_args(), build_parser(), cmd_llm_check(), cmd_llm_ping(), _handler(), close(), _model(), _resolve_task() (+4 more)

### Community 58 - "monitor.rs"
Cohesion: 0.18
Nodes (5): lagged_frame(), lagged_frame_reports_missed_count(), mirror(), monitor_ws_handler(), MonitorQuery

### Community 70 - "MonitorFollower"
Cohesion: 0.06
Nodes (15): monitor_ws_url(), MonitorFollower, _stream_id(), _wait_any(), make_event(), make(), monitor_event(), monitor_server() (+7 more)

### Community 73 - "asyncio"
Cohesion: 0.12
Nodes (19): session_record(), service(), test_is_finished(), go(), test_latest_error_status(), go(), test_latest_none_on_404(), go() (+11 more)

### Community 74 - "llm.py"
Cohesion: 0.09
Nodes (4): complete(), Completion, edge_client(), EdgePool

### Community 75 - "ArtifactQueryForm.svelte"
Cohesion: 0.13
Nodes (10): { id, label, value = $bindable(null), helper }, inputValue, Props, color, describedBy, {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	}, Props, canSubmit (+2 more)

### Community 76 - "super"
Cohesion: 0.22
Nodes (6): health(), health_returns_ok(), disabled_timer_never_fires(), first_tick_waits_a_full_interval(), ping(), PingTimer

### Community 77 - "MirrorError"
Cohesion: 0.10
Nodes (11): cmd_tasks_list(), MirrorError, list_tasks(), load_task(), load_task_file(), Task, test_missing_system(), test_query_must_take_discourse() (+3 more)

### Community 78 - "SyncFlowError"
Cohesion: 0.13
Nodes (12): NewSyncFlowSession, MockTokenProvider, deregister_device(), DeviceRegistration, get_session_details(), register_device(), SyncFlowError, Api (+4 more)

### Community 79 - "MonitorPanel.svelte"
Cohesion: 0.11
Nodes (15): event, json, Props, { selected }, isOpen, monitor, Props, { sessionId } (+7 more)

### Community 80 - "SyncFlow Artifacts Mirror (Python)"
Cohesion: 0.15
Nodes (4): Commands (run from this directory), Flow, Rules, SyncFlow Artifacts Mirror (Python)

### Community 82 - "main"
Cohesion: 0.18
Nodes (11): _leaves(), main(), test_durations(), test_llm_check(), test_llm_check_invalid(), test_session_id_conflicts_with_latest_source(), test_syncflow_source_reports_not_implemented(), test_task_without_edge_url() (+3 more)

### Community 83 - "orchestrator.rs"
Cohesion: 0.14
Nodes (5): jitter_stays_within_bounds(), launch_active_sessions(), Orchestrator, poll_delay(), SEC

### Community 84 - "SyncFlowConfig"
Cohesion: 0.42
Nodes (4): SyncFlowConfig, ProjectClient, RabbitMqParams, SyncFlowTokenProvider

### Community 85 - "build_discourse"
Cohesion: 0.26
Nodes (8): build_discourse(), _start(), Artifact, test_empty(), test_merges_consecutive_turns_and_skips_blank(), test_missing_speaker_label(), test_orders_by_speech_start(), test_qualifies_speakers_across_tracks()

### Community 87 - ".run_once"
Cohesion: 0.20
Nodes (8): ConsumerExit, CancelledByUser, StreamEnded, SyncFlowSessionListener<L>, SyncFlowSessionListenerError, AMQP, Io, QueueNotDeclared

### Community 88 - "Launch mode"
Cohesion: 0.24
Nodes (7): Dispatcher launch mode (in-process tokio), ECS launch mode (Fargate, planned), Launch mode, Process launch mode (subprocess room), Session status flow (Queued/Launching/Running/Stopped/Failed), stream-worker subcommand, ECS service app-stream-worker (2 tasks)

### Community 89 - "Backend Rules"
Cohesion: 0.25
Nodes (5): Artifact (inference model datachannel message), Query API server, Backend Rules, AppError via thiserror (src/errors.rs), docs/architecture.excalidraw

### Community 91 - "Test data"
Cohesion: 0.25
Nodes (5): Locally, or from inside the VPC, Running it, Staging (on orchestrator start), Test data, What gets written

### Community 93 - "docker-compose.service-dev.yaml"
Cohesion: 0.39
Nodes (7): x-syncflow-base anchor, Docker README, config.dev.toml mount, Multi-stage Dockerfile (rust-builder/web-builder/runtime), LLVM/Clang toolchain for LiveKit WebRTC, redis.conf template (ACL, AOF), RedisInsight

### Community 94 - "query_artifacts"
Cohesion: 0.39
Nodes (3): ArtifactRequest, fetch_artifacts(), query_artifacts()

### Community 98 - "SyncFlow Artifacts Mirror"
Cohesion: 0.29
Nodes (7): CLI, Development, Multiple edge servers, Setup, SyncFlow Artifacts Mirror, Tasks, Using it as a library

### Community 101 - "Querying it"
Cohesion: 0.33
Nodes (6): HTTP, Querying it, Request format, Watching queries live, Web UI, WebSocket

## Knowledge Gaps
- **314 isolated node(s):** `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC`, `LATEST_SESSION_CACHE_CONTROL`, `Artifacts` (+309 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 690 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **30 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `ArtifactsListener` connect `ArtifactsListener` to `llm.py`, `artifact-socket.ts`?**
  _High betweenness centrality (0.356) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `MirrorError` (e.g. with `Rules` and `cmd_llm_ping()`) actually correct?**
  _`MirrorError` has 16 INFERRED edges - model-reasoned connections that need verification._
- **What connects `syncflow-artifacts`, `NANOS_PER_MILLI`, `MILLIS_PER_SEC` to the rest of the system?**
  _314 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `common/config.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06648936170212766 - nodes in this community are weakly interconnected._
- **Why does `Sending and receiving independently` connect `artifact-socket.ts` to `ArtifactsListener`?**
  _High betweenness centrality (0.337) - this node is a cross-community bridge._
- **Should `artifacts_crud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08383838383838384 - nodes in this community are weakly interconnected._
- **Why does `ArtifactRequest` connect `artifact-socket.ts` to `WsConsoleState`, `WsConsole.svelte`, `types.ts`?**
  _High betweenness centrality (0.193) - this node is a cross-community bridge._