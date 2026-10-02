import { describe, it, expect } from 'vitest';
import type { Artifact } from '#lib/api/types';
import { newestFirst } from './artifact-utils';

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
