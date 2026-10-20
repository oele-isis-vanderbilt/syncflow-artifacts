import { describe, it, expect } from 'vitest';
import type { Artifact, ArtifactRequest } from '#lib/api/types';
import { artifactsFilename, newestFirst } from './artifact-utils';

const at = (timestamp_utc: string) => ({ timestamp_utc }) as Artifact;

describe('newestFirst', () => {
	it('sorts by timestamp, newest first', () => {
		const sorted = newestFirst([
			at('2026-10-02T10:00:00Z'),
			at('2026-10-02T12:00:00Z'),
			at('2026-10-02T11:00:00Z')
		]);
		expect(sorted.map((a) => a.timestamp_utc)).toEqual([
			'2026-10-02T12:00:00Z',
			'2026-10-02T11:00:00Z',
			'2026-10-02T10:00:00Z'
		]);
	});

	it('does not mutate the input', () => {
		const input = [at('2026-10-02T10:00:00Z'), at('2026-10-02T12:00:00Z')];
		newestFirst(input);
		expect(input[0].timestamp_utc).toBe('2026-10-02T10:00:00Z');
	});
});

describe('artifactsFilename', () => {
	const request = (start_ts: bigint | null, end_ts: bigint | null): ArtifactRequest => ({
		kind: 'transcript',
		session_id: 'sess-1',
		participant_id: 'alice',
		start_ts,
		end_ts
	});

	it('includes participant, session and compact UTC bounds', () => {
		const start = BigInt(Date.parse('2026-10-06T10:15:00Z'));
		const end = BigInt(Date.parse('2026-10-06T11:30:45Z'));
		expect(artifactsFilename(request(start, end))).toBe(
			'artifacts-alice-sess-1-20261006T101500Z-20261006T113045Z.json'
		);
	});

	it('uses "any" for unbounded start or end', () => {
		expect(artifactsFilename(request(null, null))).toBe('artifacts-alice-sess-1-any-any.json');
	});

	it('uses "all-active" when no session is set', () => {
		const rest = { ...request(null, null), session_id: undefined };
		expect(artifactsFilename(rest)).toBe('artifacts-alice-all-active-any-any.json');
		expect(artifactsFilename({ ...rest, session_id: '' })).toBe(
			'artifacts-alice-all-active-any-any.json'
		);
	});

	it('replaces filename-unsafe characters', () => {
		const r = { ...request(null, null), participant_id: 'a/b c', session_id: 'x:y' };
		expect(artifactsFilename(r)).toBe('artifacts-a_b_c-x_y-any-any.json');
	});
});
