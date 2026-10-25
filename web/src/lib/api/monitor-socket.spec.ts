import { describe, expect, it } from 'vitest';
import type { SocketLike } from './artifact-socket';
import { MonitorSocket, monitorSocketUrl, parseMonitorFrame } from './monitor-socket';
import type { MonitorMessage } from './types';

class FakeSocket implements SocketLike {
	readyState = 0;
	url = '';
	onopen: ((ev: Event) => void) | null = null;
	onmessage: ((ev: MessageEvent) => void) | null = null;
	onclose: ((ev: CloseEvent) => void) | null = null;
	onerror: ((ev: Event) => void) | null = null;

	send() {}
	close() {
		this.readyState = 3;
		this.onclose?.({} as CloseEvent);
	}
	open() {
		this.readyState = 1;
		this.onopen?.({} as Event);
	}
	receiveRaw(data: unknown) {
		this.onmessage?.({ data } as MessageEvent);
	}
}

function setup() {
	const fake = new FakeSocket();
	const statuses: string[] = [];
	const messages: MonitorMessage[] = [];
	const socket = new MonitorSocket({
		sessionId: 's1',
		createSocket: (url) => {
			fake.url = url;
			return fake;
		},
		url: 'ws://test/api/monitor/ws?session_id=s1',
		onmessage: (m) => messages.push(m),
		onstatus: (s) => statuses.push(s)
	});
	socket.connect();
	fake.open();
	return { fake, socket, statuses, messages };
}

describe('monitorSocketUrl', () => {
	it('picks the scheme and encodes the session id', () => {
		expect(monitorSocketUrl('a b/c', { protocol: 'https:', host: 'x.com' })).toBe(
			'wss://x.com/api/monitor/ws?session_id=a%20b%2Fc'
		);
		expect(monitorSocketUrl('test-session', { protocol: 'http:', host: 'localhost:5173' })).toBe(
			'ws://localhost:5173/api/monitor/ws?session_id=test-session'
		);
	});
});

describe('parseMonitorFrame', () => {
	it('accepts event and lagged frames only', () => {
		expect(parseMonitorFrame('{"type":"lagged","missed":3}')).toEqual({
			type: 'lagged',
			missed: 3
		});
		expect(parseMonitorFrame('{"type":"event","id":"1-0"}')).toMatchObject({ id: '1-0' });
		expect(parseMonitorFrame('not json')).toBeNull();
		expect(parseMonitorFrame('{"type":"other"}')).toBeNull();
		expect(parseMonitorFrame('null')).toBeNull();
		expect(parseMonitorFrame(42)).toBeNull();
	});
});

describe('MonitorSocket', () => {
	it('reports status and forwards messages', () => {
		const { fake, socket, statuses, messages } = setup();
		expect(statuses).toEqual(['connecting', 'open']);

		fake.receiveRaw(JSON.stringify({ type: 'lagged', missed: 2 }));
		fake.receiveRaw('garbage');
		expect(messages).toEqual([{ type: 'lagged', missed: 2 }]);

		socket.close();
		expect(statuses.at(-1)).toBe('closed');
	});

	it('keeps the error status when the socket closes after an error', () => {
		const { fake, statuses } = setup();
		fake.onerror?.({} as Event);
		fake.close();
		expect(statuses.at(-1)).toBe('error');
	});

	it('does not open a second connection', () => {
		const { socket, statuses } = setup();
		socket.connect();
		expect(statuses).toEqual(['connecting', 'open']);
	});
});
