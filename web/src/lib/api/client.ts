/**
 * The only module that talks to the query API.
 * Pages and components import from here; they never call fetch('/api/...') directly.
 *
 * In dev, Vite proxies /api to the Rust server (see vite.config.ts).
 * In production, the Rust server serves both /api and this app, so paths are same-origin.
 */

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string
	) {
		super(message);
	}
}

export async function apiGet<T>(path: string, fetchFn: typeof fetch = fetch): Promise<T> {
	const res = await fetchFn(`/api${path}`, { headers: { Accept: 'application/json' } });
	if (!res.ok) {
		throw new ApiError(res.status, (await res.text()) || res.statusText);
	}
	return (await res.json()) as T;
}

import type { SessionRecord, SessionDetails, Artifact, ArtifactRequest } from './types';

/** Fetch all sessions */
export const listSessions = (f?: typeof fetch): Promise<SessionRecord[]> =>
	apiGet<SessionRecord[]>('/sessions', f);

/** Fetch a session's details from SyncFlow, via the query API */
export const getSessionDetails = (sessionId: string, f?: typeof fetch): Promise<SessionDetails> =>
	apiGet<SessionDetails>(`/sessions/${encodeURIComponent(sessionId)}`, f);

/** Query artifacts by session, participant, and optional time range */
export async function queryArtifacts(
	request: ArtifactRequest,
	fetchFn: typeof fetch = fetch
): Promise<Artifact[]> {
	// Convert bigint to number for JSON serialization (safe for ms timestamps)
	const body = {
		kind: request.kind,
		session_id: request.session_id,
		participant_id: request.participant_id,
		start_ts: request.start_ts !== null ? Number(request.start_ts) : null,
		end_ts: request.end_ts !== null ? Number(request.end_ts) : null
	};

	const res = await fetchFn('/api/artifacts', {
		method: 'POST',
		headers: {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		},
		body: JSON.stringify(body)
	});

	if (!res.ok) {
		throw new ApiError(res.status, (await res.text()) || res.statusText);
	}

	return (await res.json()) as Artifact[];
}
