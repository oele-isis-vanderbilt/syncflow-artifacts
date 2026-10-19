import { describe, expect, it } from 'vitest';
import { TEST_PARTICIPANTS, TEST_SESSION_ID } from './test-data';

describe('test data constants', () => {
	it('matches the seeded session and participants', () => {
		expect(TEST_SESSION_ID).toBe('test-session');
		expect(TEST_PARTICIPANTS).toHaveLength(10);
		expect(TEST_PARTICIPANTS[0]).toBe('ssmv2601');
		expect(TEST_PARTICIPANTS[9]).toBe('ssmv2610');
	});
});
