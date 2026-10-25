import { describe, expect, it } from 'vitest';
import type { ApiEvent } from '#lib/api/types';
import {
	appendCapped,
	clientKey,
	clientLabel,
	countClients,
	dotLabel,
	formatSpan,
	layout,
	maxOffset,
	toReceived,
	visibleWindow,
	zoomIn,
	zoomOut,
	type MonitorEvent,
	type ReceivedEvent
} from './timeline';

function event(
	id: string,
	servedAt: number,
	origin: Partial<ApiEvent['origin']> = {},
	extra: Partial<ApiEvent> = {}
): ReceivedEvent {
	const message: MonitorEvent = {
		type: 'event',
		id,
		event: {
			replica_id: 'api-1',
			origin: {
				transport: 'http',
				client_ip: '10.0.0.9',
				connection_id: null,
				packet_id: null,
				delay_ms: null,
				...origin
			},
			request: {
				kind: 'transcript',
				session_id: 's1',
				participant_id: 'p1',
				start_ts: null,
				end_ts: null
			},
			served_at: new Date(servedAt).toISOString(),
			latency_ms: 2,
			status: 200,
			error: null,
			artifact_keys: [],
			...extra
		},
		artifacts: [],
		missing: []
	};
	return toReceived(message, servedAt + 5);
}

const ws = (connection_id: string) => ({
	transport: 'ws' as const,
	client_ip: '10.0.0.7',
	connection_id
});

describe('zoom', () => {
	it('steps through the levels and clamps at both ends', () => {
		expect(zoomIn(50)).toBe(25);
		expect(zoomIn(10)).toBe(10);
		expect(zoomIn(Infinity)).toBe(250);
		expect(zoomOut(50)).toBe(100);
		expect(zoomOut(250)).toBe(Infinity);
		expect(zoomOut(Infinity)).toBe(Infinity);
	});
});

describe('client rows', () => {
	it('keys WS by connection and HTTP by IP', () => {
		const a = event('1', 0, ws('3f2a9b')).message.event;
		const b = event('2', 0, ws('91bc00')).message.event;
		const h = event('3', 0).message.event;
		expect(clientKey(a)).not.toBe(clientKey(b));
		expect(clientKey(h)).toBe('10.0.0.9|http');
		expect(clientLabel(a)).toBe('10.0.0.7 · ws 3f2a');
		expect(clientLabel(h)).toBe('10.0.0.9 · http');
	});

	it('counts distinct clients', () => {
		const events = [event('1', 0, ws('a')), event('2', 0, ws('a')), event('3', 0), event('4', 0)];
		expect(countClients(events)).toBe(2);
	});
});

describe('appendCapped', () => {
	it('drops the oldest entries past the cap', () => {
		expect(appendCapped([1, 2, 3], 4, 3)).toEqual([2, 3, 4]);
		expect(appendCapped([1], 2, 3)).toEqual([1, 2]);
	});
});

describe('visibleWindow', () => {
	const items = Array.from({ length: 10 }, (_, i) => i);

	it('follows the newest events at offset 0', () => {
		expect(visibleWindow(items, 3, 0)).toEqual([7, 8, 9]);
		expect(visibleWindow(items, Infinity, 0)).toEqual(items);
	});

	it('scrolls back by offset and clamps', () => {
		expect(visibleWindow(items, 3, 2)).toEqual([5, 6, 7]);
		expect(visibleWindow(items, 3, 99)).toEqual([0, 1, 2]);
		expect(maxOffset(10, 3)).toBe(7);
		expect(maxOffset(2, 3)).toBe(0);
		expect(maxOffset(10, Infinity)).toBe(0);
	});
});

describe('layout', () => {
	it('places dots by time with one lane per client in order of appearance', () => {
		const window = [
			event('1-0', 1000, ws('aaaa')),
			event('2-0', 1500),
			event('3-0', 3000, ws('aaaa'))
		];
		const result = layout(window, [{ afterId: '2-0', missed: 4, receivedAt: 0 }]);
		expect(result.lanes.map((l) => l.label)).toEqual(['10.0.0.7 · ws aaaa', '10.0.0.9 · http']);
		expect(result.dots.map((d) => [d.lane, d.xPct])).toEqual([
			[0, 0],
			[1, 25],
			[0, 100]
		]);
		expect(result.markers).toEqual([{ xPct: 25, missed: 4 }]);
		expect(result.start).toBe(1000);
		expect(result.end).toBe(3000);
	});

	it('centres a window with no time span', () => {
		expect(layout([event('1-0', 1000)], []).dots[0].xPct).toBe(50);
		const same = layout([event('1-0', 1000), event('2-0', 1000)], []);
		expect(same.dots.map((d) => d.xPct)).toEqual([50, 50]);
	});

	it('skips markers outside the window and handles an empty window', () => {
		const result = layout([event('5-0', 1000)], [{ afterId: '1-0', missed: 2, receivedAt: 0 }]);
		expect(result.markers).toEqual([]);
		expect(layout([], [])).toEqual({ lanes: [], dots: [], markers: [], start: null, end: null });
	});
});

describe('labels', () => {
	it('describes a dot and formats spans', () => {
		const ok = event('1-0', Date.UTC(2026, 9, 25, 14, 2, 13, 402));
		expect(dotLabel(ok)).toMatch(/^http query \d\d:\d\d:13\.402, 200, 0 artifacts$/);
		const failed = event('2-0', 0, {}, { status: 400, error: 'Invalid session_id' });
		expect(dotLabel(failed)).toContain('400, Invalid session_id');
		expect(formatSpan(320)).toBe('320 ms');
		expect(formatSpan(8760)).toBe('8.8 s');
		expect(formatSpan(123_000)).toBe('2m 03s');
	});
});
