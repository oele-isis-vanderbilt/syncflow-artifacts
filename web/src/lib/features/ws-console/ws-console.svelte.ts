import { ArtifactSocket, type SocketStatus } from '#lib/api/artifact-socket';
import { ApiError } from '#lib/api/client';
import type { Artifact, ArtifactRequest } from '#lib/api/types';

/** One sent packet and, once it arrives, its reply. */
export interface PacketEntry {
	packetId: string;
	request: ArtifactRequest;
	/** Requested delay; null means the server default. */
	delayMs: number | null;
	sentAt: number;
	receivedAt: number | null;
	state: 'pending' | 'ok' | 'error';
	artifacts: Artifact[];
	error: string | null;
}

/** Most recent packets kept in the log; older ones are dropped. */
const MAX_PACKETS = 200;

/** Reactive state for the WebSocket console: connection status and a packet log. */
export class WsConsoleState {
	status = $state<SocketStatus>('closed');
	packets = $state<PacketEntry[]>([]);
	selectedId = $state<string | null>(null);

	readonly selected = $derived(this.packets.find((p) => p.packetId === this.selectedId) ?? null);
	readonly pendingCount = $derived(this.packets.filter((p) => p.state === 'pending').length);

	private socket = new ArtifactSocket({ onstatus: (s) => (this.status = s) });

	connect() {
		this.socket.connect();
	}

	disconnect() {
		this.socket.close();
	}

	/** Sends `burst` copies of the request, each with its own packet id. */
	send(request: ArtifactRequest, delayMs: number | null, burst = 1) {
		for (let i = 0; i < burst; i++) {
			const { packetId, result } = this.socket.request(request, delayMs ?? undefined);
			this.packets.unshift({
				packetId,
				request,
				delayMs,
				sentAt: performance.now(),
				receivedAt: null,
				state: 'pending',
				artifacts: [],
				error: null
			});
			this.packets.length = Math.min(this.packets.length, MAX_PACKETS);
			result.then(
				(artifacts) => this.settle(packetId, { state: 'ok', artifacts }),
				(e: unknown) =>
					this.settle(packetId, {
						state: 'error',
						error: e instanceof ApiError ? `${e.status || ''} ${e.message}`.trim() : String(e)
					})
			);
		}
	}

	clear() {
		this.packets = this.packets.filter((p) => p.state === 'pending');
		this.selectedId = null;
	}

	private settle(packetId: string, update: Partial<PacketEntry>) {
		const entry = this.packets.find((p) => p.packetId === packetId);
		if (!entry) return;
		Object.assign(entry, update, { receivedAt: performance.now() });
		if (update.state === 'ok' && this.selectedId === null) this.selectedId = packetId;
	}
}
