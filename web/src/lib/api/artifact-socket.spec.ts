import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ApiError } from './client';
import { ArtifactSocket, artifactSocketUrl, type SocketLike } from './artifact-socket';
import type { Artifact, ArtifactRequest } from './types';

class FakeSocket implements SocketLike {
	readyState = 0;
	sent: Record<string, unknown>[] = [];
	onopen: ((ev: Event) => void) | null = null;
	onmessage: ((ev: MessageEvent) => void) | null = null;
	onclose: ((ev: CloseEvent) => void) | null = null;
	onerror: ((ev: Event) => void) | null = null;

	send(data: string) {
		this.sent.push(JSON.parse(data));
	}
	close() {
		this.readyState = 3;
		this.onclose?.({} as CloseEvent);
	}
	open() {
		this.readyState = 1;
		this.onopen?.({} as Event);
	}
	receive(message: unknown) {
		this.onmessage?.({ data: JSON.stringify(message) } as MessageEvent);
	}
}

const request: ArtifactRequest = {
	kind: 'transcript',
	session_id: 's1',
	participant_id: 'p1',
	start_ts: 1000n,
	end_ts: null
};

const artifact = { kind: 'transcript', transcript: 'hi' } as unknown as Artifact;

function setup() {
	const fake = new FakeSocket();
	const statuses: string[] = [];
	const socket = new ArtifactSocket({
		url: 'ws://test/api/artifacts/ws',
		timeoutMs: 1000,
		createSocket: () => fake,
		onstatus: (s) => statuses.push(s)
	});
	socket.connect();
	fake.open();
	return { fake, socket, statuses };
}

describe('artifactSocketUrl', () => {
	it('uses wss for https pages', () => {
		expect(artifactSocketUrl({ protocol: 'https:', host: 'a.com' })).toBe(
			'wss://a.com/api/artifacts/ws'
		);
		expect(artifactSocketUrl({ protocol: 'http:', host: 'localhost:5173' })).toBe(
			'ws://localhost:5173/api/artifacts/ws'
		);
	});
});

describe('ArtifactSocket', () => {
	beforeEach(() => vi.useFakeTimers());
	afterEach(() => vi.useRealTimers());

	it('sends the request with a packet id and numeric timestamps', () => {
		const { fake, socket, statuses } = setup();
		const { packetId } = socket.request(request, 500);
		expect(statuses).toEqual(['connecting', 'open']);
		expect(fake.sent[0]).toEqual({
			packet_id: packetId,
			delay_ms: 500,
			kind: 'transcript',
			session_id: 's1',
			participant_id: 'p1',
			start_ts: 1000,
			end_ts: null
		});
	});

	it('omits delay_ms when not given', () => {
		const { fake, socket } = setup();
		socket.request(request);
		expect(fake.sent[0]).not.toHaveProperty('delay_ms');
	});

	it('matches out-of-order replies by packet id', async () => {
		const { fake, socket } = setup();
		const first = socket.request(request);
		const second = socket.request(request);
		fake.receive({ type: 'artifacts', packet_id: second.packetId, artifacts: [] });
		fake.receive({ type: 'artifacts', packet_id: first.packetId, artifacts: [artifact] });
		await expect(second.result).resolves.toEqual([]);
		await expect(first.result).resolves.toEqual([artifact]);
	});

	it('rejects with the server status on an error reply', async () => {
		const { fake, socket } = setup();
		const sent = socket.request(request);
		fake.receive({ type: 'error', packet_id: sent.packetId, status: 400, error: 'bad' });
		await expect(sent.result).rejects.toEqual(new ApiError(400, 'bad'));
	});

	it('rejects pending requests when the connection closes', async () => {
		const { fake, socket, statuses } = setup();
		const sent = socket.request(request);
		fake.close();
		await expect(sent.result).rejects.toBeInstanceOf(ApiError);
		expect(statuses.at(-1)).toBe('closed');
	});

	it('times out requests without a reply', async () => {
		const { socket } = setup();
		const sent = socket.request(request);
		vi.advanceTimersByTime(1000);
		await expect(sent.result).rejects.toMatchObject({ status: 408 });
	});

	it('rejects requests sent before the socket is open', async () => {
		const socket = new ArtifactSocket({ createSocket: () => new FakeSocket() });
		const sent = socket.request(request);
		await expect(sent.result).rejects.toMatchObject({ message: 'Not connected' });
	});
});
