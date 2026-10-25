/**
 * WebSocket client for `/api/monitor/ws`, the live mirror of a session's artifact queries.
 *
 * Receive-only: the server sends a `MonitorMessage` for every query served for the session
 * (from any replica, over HTTP or WS) after the connection opened. There is no replay.
 */

import type { SocketLike, SocketStatus } from './artifact-socket';
import type { MonitorMessage } from './types';

export interface MonitorSocketOptions {
	sessionId: string;
	/** Defaults to `/api/monitor/ws?session_id=…` on the current origin. */
	url?: string;
	onmessage: (message: MonitorMessage) => void;
	onstatus?: (status: SocketStatus) => void;
	createSocket?: (url: string) => SocketLike;
}

/** The mirror WebSocket URL for `sessionId` on the current origin. */
export function monitorSocketUrl(
	sessionId: string,
	loc: Pick<Location, 'protocol' | 'host'> = location
): string {
	const protocol = loc.protocol === 'https:' ? 'wss:' : 'ws:';
	return `${protocol}//${loc.host}/api/monitor/ws?session_id=${encodeURIComponent(sessionId)}`;
}

/** Parses a frame; returns null for anything that isn't a known `MonitorMessage`. */
export function parseMonitorFrame(data: unknown): MonitorMessage | null {
	if (typeof data !== 'string') return null;
	let value: unknown;
	try {
		value = JSON.parse(data);
	} catch {
		// The server only sends JSON; ignore anything else.
		return null;
	}
	if (typeof value !== 'object' || value === null) return null;
	const type = (value as { type?: unknown }).type;
	return type === 'event' || type === 'lagged' ? (value as MonitorMessage) : null;
}

export class MonitorSocket {
	private socket: SocketLike | null = null;
	private readonly options: MonitorSocketOptions;
	status: SocketStatus = 'closed';

	constructor(options: MonitorSocketOptions) {
		this.options = options;
	}

	/** Opens the connection; does nothing if one is already open or opening. */
	connect(): void {
		if (this.socket) return;
		const url = this.options.url ?? monitorSocketUrl(this.options.sessionId);
		const create = this.options.createSocket ?? ((u: string) => new WebSocket(u));
		const socket = create(url);
		this.socket = socket;
		this.setStatus('connecting');

		socket.onopen = () => this.setStatus('open');
		socket.onmessage = (ev) => {
			const message = parseMonitorFrame(ev.data);
			if (message) this.options.onmessage(message);
		};
		socket.onerror = () => this.setStatus('error');
		socket.onclose = () => {
			if (this.socket !== socket) return;
			this.socket = null;
			if (this.status !== 'error') this.setStatus('closed');
		};
	}

	/** Closes the connection. */
	close(): void {
		const socket = this.socket;
		this.socket = null;
		socket?.close();
		this.setStatus('closed');
	}

	private setStatus(status: SocketStatus): void {
		this.status = status;
		this.options.onstatus?.(status);
	}
}
