import type { SessionStatus } from '#lib/api/types';

/**
 * Check if a session is active (can be navigated to for artifact queries).
 * Active sessions are those that are not stopped or failed.
 */
export function isActiveSession(status: SessionStatus): boolean {
	return status !== 'stopped' && status !== 'failed';
}

/**
 * Format a Unix timestamp in milliseconds to a locale string.
 */
export function formatTimestamp(ts: bigint | number): string {
	const date = new Date(Number(ts));
	return date.toLocaleString();
}

/**
 * Format a duration in seconds as e.g. "1h 2m 3s".
 */
export function formatDuration(totalSecs: number): string {
	const secs = Math.max(0, Math.floor(totalSecs));
	const h = Math.floor(secs / 3600);
	const m = Math.floor((secs % 3600) / 60);
	const s = secs % 60;
	if (h > 0) return `${h}h ${m}m ${s}s`;
	if (m > 0) return `${m}m ${s}s`;
	return `${s}s`;
}
