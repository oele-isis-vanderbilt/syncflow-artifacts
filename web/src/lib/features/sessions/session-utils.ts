import type { SessionStatus } from '#lib/api/types';

/**
 * Check if a session is active (can be navigated to for artifact queries).
 * Active sessions are those that are not stopped or failed.
 */
export function isActiveSession(status: SessionStatus): boolean {
	return status !== 'stopped' && status !== 'failed';
}

/**
 * Format a bigint timestamp (milliseconds) to a locale string.
 */
export function formatTimestamp(ts: bigint): string {
	const date = new Date(Number(ts));
	return date.toLocaleString();
}
