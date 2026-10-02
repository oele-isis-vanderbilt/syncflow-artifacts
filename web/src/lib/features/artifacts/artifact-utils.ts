import type { Artifact } from '#lib/api/types';

/**
 * Return a copy of the artifacts sorted newest first by `timestamp_utc`.
 */
export function newestFirst(artifacts: Artifact[]): Artifact[] {
	return [...artifacts].sort((a, b) => Date.parse(b.timestamp_utc) - Date.parse(a.timestamp_utc));
}
