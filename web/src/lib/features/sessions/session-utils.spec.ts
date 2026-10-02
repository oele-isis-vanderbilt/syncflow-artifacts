import { describe, it, expect } from 'vitest';
import { formatDuration } from './session-utils';

describe('formatDuration', () => {
	it('formats seconds only', () => {
		expect(formatDuration(42)).toBe('42s');
	});

	it('formats minutes and hours', () => {
		expect(formatDuration(125)).toBe('2m 5s');
		expect(formatDuration(3723)).toBe('1h 2m 3s');
	});

	it('clamps negative durations to zero', () => {
		expect(formatDuration(-5)).toBe('0s');
	});
});
