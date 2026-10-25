import { MonitorSocket } from '#lib/api/monitor-socket';
import type { SocketStatus } from '#lib/api/artifact-socket';
import type { MonitorMessage } from '#lib/api/types';
import {
	MAX_EVENTS,
	appendCapped,
	countClients,
	layout,
	maxOffset,
	toReceived,
	visibleWindow,
	zoomIn,
	zoomOut,
	type LaggedMarker,
	type ReceivedEvent
} from './timeline';

/** Most `lagged` markers kept; each covers a gap, so a handful is plenty. */
const MAX_MARKERS = 200;

/** Reactive state for a session's live query monitor. */
export class MonitorState {
	status = $state<SocketStatus>('closed');
	/** Received events, oldest first. Raw: entries are replaced, never mutated. */
	events = $state.raw<ReceivedEvent[]>([]);
	lagged = $state.raw<LaggedMarker[]>([]);
	selectedId = $state<string | null>(null);
	/** Requests in view (see `ZOOM_LEVELS`). */
	zoom = $state(50);
	/** Events between the newest one and the window's end; 0 while following. */
	offset = $state(0);
	follow = $state(true);

	readonly maxOffset = $derived(maxOffset(this.events.length, this.zoom));
	readonly window = $derived(visibleWindow(this.events, this.zoom, this.follow ? 0 : this.offset));
	readonly layout = $derived(layout(this.window, this.lagged));
	readonly selected = $derived(this.events.find((e) => e.message.id === this.selectedId) ?? null);
	readonly clientCount = $derived(countClients(this.events));
	readonly missedTotal = $derived(this.lagged.reduce((sum, m) => sum + m.missed, 0));

	private socket: MonitorSocket;

	constructor(sessionId: string) {
		this.socket = new MonitorSocket({
			sessionId,
			onstatus: (s) => (this.status = s),
			onmessage: (m) => this.receive(m)
		});
	}

	connect() {
		this.socket.connect();
	}

	disconnect() {
		this.socket.close();
	}

	zoomIn() {
		this.zoom = zoomIn(this.zoom);
		this.clampOffset();
	}

	zoomOut() {
		this.zoom = zoomOut(this.zoom);
		this.clampOffset();
	}

	showAll() {
		this.zoom = Infinity;
		this.offset = 0;
	}

	/** Scrolls back `offset` events from the newest; stops following unless back at 0. */
	scrollTo(offset: number) {
		this.offset = Math.min(Math.max(0, Math.round(offset)), this.maxOffset);
		this.follow = this.offset === 0;
	}

	setFollow(follow: boolean) {
		this.follow = follow;
		if (follow) this.offset = 0;
	}

	select(id: string) {
		this.selectedId = id;
	}

	/** Selects the previous (-1) or next (+1) event in arrival order, keeping it in view. */
	step(direction: -1 | 1) {
		if (this.events.length === 0) return;
		const current = this.events.findIndex((e) => e.message.id === this.selectedId);
		const index =
			current === -1
				? this.events.length - 1
				: Math.min(Math.max(0, current + direction), this.events.length - 1);
		this.selectedId = this.events[index].message.id;
		this.reveal(index);
	}

	/** Forgets everything received so far. */
	clear() {
		this.events = [];
		this.lagged = [];
		this.selectedId = null;
		this.offset = 0;
		this.follow = true;
	}

	private receive(message: MonitorMessage) {
		const now = Date.now();
		if (message.type === 'lagged') {
			const afterId = this.events.at(-1)?.message.id ?? null;
			this.lagged = appendCapped(
				this.lagged,
				{ afterId, missed: message.missed, receivedAt: now },
				MAX_MARKERS
			);
			return;
		}
		const wasFull = this.events.length >= MAX_EVENTS;
		this.events = appendCapped(this.events, toReceived(message, now), MAX_EVENTS);
		// While scrolled back, keep the same events in view as new ones arrive. An evicted
		// event at the front doesn't move the window, since offsets count from the end.
		if (!this.follow) this.offset = Math.min(this.offset + 1, this.maxOffset);
		if (wasFull && this.selectedId !== null && !this.selected) this.selectedId = null;
	}

	/** Moves the window so the event at `index` is visible. */
	private reveal(index: number) {
		const fromEnd = this.events.length - 1 - index;
		const start = this.follow ? 0 : this.offset;
		const size = Number.isFinite(this.zoom) ? this.zoom : this.events.length;
		if (fromEnd >= start && fromEnd < start + size) return;
		this.scrollTo(fromEnd < start ? fromEnd : fromEnd - size + 1);
	}

	private clampOffset() {
		if (!this.follow) this.scrollTo(this.offset);
	}
}
