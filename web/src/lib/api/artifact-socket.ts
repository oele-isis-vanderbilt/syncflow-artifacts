/**
 * WebSocket client for `/api/artifacts/ws`, next to `client.ts` as part of the API layer.
 *
 * Each request is sent with a fresh `packet_id`; the server waits its delay, runs the same
 * query as `POST /api/artifacts` and replies with that `packet_id`. Replies can arrive out
 * of order, so they are matched to pending requests by id.
 */

import { ApiError } from './client';
import type { Artifact, ArtifactRequest, WsArtifactRequest, WsServerMessage } from './types';

export type SocketStatus = 'connecting' | 'open' | 'closed' | 'error';

/** The subset of the browser `WebSocket` this client uses, so tests can supply a fake. */
export interface SocketLike {
	readonly readyState: number;
	onopen: ((ev: Event) => void) | null;
	onmessage: ((ev: MessageEvent) => void) | null;
	onclose: ((ev: CloseEvent) => void) | null;
	onerror: ((ev: Event) => void) | null;
	send(data: string): void;
	close(): void;
}

export interface ArtifactSocketOptions {
	/** Defaults to `/api/artifacts/ws` on the current origin. */
	url?: string;
	/** Rejects a request that has no reply after this long (ms). Default 30000. */
	timeoutMs?: number;
	onstatus?: (status: SocketStatus) => void;
	createSocket?: (url: string) => SocketLike;
}

/** A sent request: its packet id right away, its artifacts once the server replies. */
export interface SentRequest {
	packetId: string;
	result: Promise<Artifact[]>;
}

interface Pending {
	resolve: (artifacts: Artifact[]) => void;
	reject: (error: ApiError) => void;
	timer: ReturnType<typeof setTimeout>;
}

const OPEN = 1;

/** The WebSocket URL for artifact queries on the current origin. */
export function artifactSocketUrl(loc: Pick<Location, 'protocol' | 'host'> = location): string {
	const protocol = loc.protocol === 'https:' ? 'wss:' : 'ws:';
	return `${protocol}//${loc.host}/api/artifacts/ws`;
}

export class ArtifactSocket {
	private socket: SocketLike | null = null;
	private pending = new Map<string, Pending>();
	private readonly options: ArtifactSocketOptions;
	status: SocketStatus = 'closed';

	constructor(options: ArtifactSocketOptions = {}) {
		this.options = options;
	}

	/** Opens the connection; does nothing if one is already open or opening. */
	connect(): void {
		if (this.socket) return;
		const url = this.options.url ?? artifactSocketUrl();
		const create = this.options.createSocket ?? ((u: string) => new WebSocket(u));
		const socket = create(url);
		this.socket = socket;
		this.setStatus('connecting');

		socket.onopen = () => this.setStatus('open');
		socket.onmessage = (ev) => this.handleMessage(ev.data);
		socket.onerror = () => this.setStatus('error');
		socket.onclose = () => {
			if (this.socket !== socket) return;
			this.socket = null;
			this.failAll(new ApiError(0, 'Connection closed'));
			if (this.status !== 'error') this.setStatus('closed');
		};
	}

	/** Closes the connection and rejects every pending request. */
	close(): void {
		const socket = this.socket;
		this.socket = null;
		socket?.close();
		this.failAll(new ApiError(0, 'Connection closed'));
		this.setStatus('closed');
	}

	/** Sends an artifact query; `delayMs` overrides the server's default wait. */
	request(request: ArtifactRequest, delayMs?: number): SentRequest {
		const packetId = crypto.randomUUID();
		const socket = this.socket;
		if (!socket || socket.readyState !== OPEN) {
			return { packetId, result: Promise.reject(new ApiError(0, 'Not connected')) };
		}

		// bigint timestamps can't be JSON-serialized; ms timestamps fit in a number.
		const message: Omit<WsArtifactRequest, 'start_ts' | 'end_ts'> & {
			start_ts: number | null;
			end_ts: number | null;
		} = {
			packet_id: packetId,
			kind: request.kind,
			session_id: request.session_id,
			participant_id: request.participant_id,
			start_ts: request.start_ts !== null ? Number(request.start_ts) : null,
			end_ts: request.end_ts !== null ? Number(request.end_ts) : null
		};
		if (delayMs !== undefined) message.delay_ms = delayMs;

		const result = new Promise<Artifact[]>((resolve, reject) => {
			const timer = setTimeout(() => {
				this.pending.delete(packetId);
				reject(new ApiError(408, 'Timed out waiting for a reply'));
			}, this.options.timeoutMs ?? 30_000);
			this.pending.set(packetId, { resolve, reject, timer });
		});
		socket.send(JSON.stringify(message));
		return { packetId, result };
	}

	private handleMessage(data: unknown): void {
		if (typeof data !== 'string') return;
		let message: WsServerMessage;
		try {
			message = JSON.parse(data) as WsServerMessage;
		} catch {
			// Not ours to handle: the server only sends JSON, so ignore anything else.
			return;
		}
		if (message.packet_id === null) return;
		const pending = this.pending.get(message.packet_id);
		if (!pending) return;
		this.pending.delete(message.packet_id);
		clearTimeout(pending.timer);
		if (message.type === 'artifacts') {
			pending.resolve(message.artifacts);
		} else {
			pending.reject(new ApiError(message.status, message.error));
		}
	}

	private failAll(error: ApiError): void {
		for (const { reject, timer } of this.pending.values()) {
			clearTimeout(timer);
			reject(error);
		}
		this.pending.clear();
	}

	private setStatus(status: SocketStatus): void {
		this.status = status;
		this.options.onstatus?.(status);
	}
}
