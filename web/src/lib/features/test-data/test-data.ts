/**
 * The fixed test session written by `syncflow-artifacts seed` (see docs/test-data.md).
 * It has no SyncFlow record, only artifacts, so pages for it skip SyncFlow details.
 */

/** Session ID of the seeded test data. */
export const TEST_SESSION_ID = 'test-session';

/** Participants with seeded transcripts: ssmv2601 … ssmv2610. */
export const TEST_PARTICIPANTS: readonly string[] = Array.from(
	{ length: 10 },
	(_, i) => `ssmv${2601 + i}`
);

/** Default start of the seeded session (UTC); transcripts span roughly the next 30 minutes. */
export const TEST_SESSION_START = new Date('2026-10-15T14:00:00Z');
