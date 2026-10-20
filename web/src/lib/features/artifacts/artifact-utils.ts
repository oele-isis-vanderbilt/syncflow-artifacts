import type { Artifact, ArtifactRequest } from '#lib/api/types';

/**
 * Return a copy of the artifacts sorted newest first by `timestamp_utc`.
 */
export function newestFirst(artifacts: Artifact[]): Artifact[] {
	return [...artifacts].sort((a, b) => Date.parse(b.timestamp_utc) - Date.parse(a.timestamp_utc));
}

/** Replace characters that are unsafe in filenames with `_`. */
function filenameSafe(value: string): string {
	return value.replace(/[^A-Za-z0-9._-]/g, '_');
}

/** Format an epoch-ms bound as compact UTC (`20261006T101500Z`), or `any` when unbounded. */
function formatBound(ts: bigint | null): string {
	if (ts === null) return 'any';
	return new Date(Number(ts))
		.toISOString()
		.replace(/[-:]/g, '')
		.replace(/\.\d{3}/, '');
}

/**
 * Filename for a JSON export of an artifact query:
 * `artifacts-{participant}-{session_id}-{start}-{end}.json`, with `all-active` when no session
 * is set (the query merged every active session).
 */
export function artifactsFilename(request: ArtifactRequest): string {
	return [
		'artifacts',
		filenameSafe(request.participant_id),
		filenameSafe(request.session_id || 'all-active'),
		formatBound(request.start_ts),
		formatBound(request.end_ts)
	]
		.join('-')
		.concat('.json');
}

/** Trigger a browser download of `data` as a pretty-printed JSON file. */
export function downloadJson(filename: string, data: unknown): void {
	const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
	const url = URL.createObjectURL(blob);
	const link = document.createElement('a');
	link.href = url;
	link.download = filename;
	link.click();
	URL.revokeObjectURL(url);
}
