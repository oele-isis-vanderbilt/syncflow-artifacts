## Errors
- Library-style modules return Result<T, AppError> (or your error type); use ? and add context with a variant, not strings.
- Don't swallow errors with let _ = or .ok() unless there's a comment saying why.

## Async and tasks
- Every spawned task takes a CancellationToken (or your shutdown mechanism) and exits cleanly on it.
- Don't hold a lock across .await.
- Bound channels and queues; no unbounded growth from message bursts.

## External systems
- RabbitMQ: say when messages are acked (after processing, or on receipt), and what happens to bad messages.
- LiveKit: a Room Task must leave the room and clean up on cancel or error.
- Redis: every write sets a TTL; use the client in `src/redis` to avoid multiple connections and add necessary functionality as needed.

## Logging
- Use tracing with structured fields (session_id, room, participant), not string formatting.
- Never log tokens, credentials or full Artifact payloads.

## Testing
- New behavior gets a test
- Use the fixtures in tests/ instead of building messages by hand.

## Style
- Prefer small modules; keep main.rs and subcommand entry points thin.
- Public items get a one-line doc comment.

## Documentation
- Any changes to the architecture should update the architecture diagram in `docs/architecture.excalidraw` and the architecture section of `README.md`.