/**
 * Pure timeline logic for the session monitor: zoom levels, client rows, the visible
 * window, and dot positions. Kept free of Svelte so it can be unit-tested.
 */

import type { ApiEvent, MonitorMessage } from '#lib/api/types';

/** An `event` frame from the mirror. */
export type MonitorEvent = Extract<MonitorMessage, { type: 'event' }>;

/** A received event, with `served_at` parsed once. */
export interface ReceivedEvent {
	message: MonitorEvent;
	/** `event.served_at` in ms since the epoch. */
	servedAt: number;
	/** Browser time when the frame arrived (ms since the epoch). */
	receivedAt: number;
}

/** A `lagged` frame, pinned to the event received just before it. */
export interface LaggedMarker {
	/** Stream id of the last event received before the gap; null if none yet. */
	afterId: string | null;
	missed: number;
	receivedAt: number;
}

/** Requests that fill the view, from most zoomed in to all of them. */
export const ZOOM_LEVELS: readonly number[] = [10, 25, 50, 100, 250, Infinity];

/** Events kept in the browser; older ones are dropped. */
export const MAX_EVENTS = 2000;

/** Zooms in: fewer requests in view. Stays at the smallest level. */
export function zoomIn(size: number): number {
	const smaller = ZOOM_LEVELS.filter((level) => level < size);
	return smaller.at(-1) ?? ZOOM_LEVELS[0];
}

/** Zooms out: more requests in view. Stays at "all". */
export function zoomOut(size: number): number {
	return ZOOM_LEVELS.find((level) => level > size) ?? Infinity;
}

/** Turns a received frame into a timeline entry. */
export function toReceived(message: MonitorEvent, receivedAt: number): ReceivedEvent {
	const servedAt = Date.parse(message.event.served_at);
	return { message, servedAt: Number.isNaN(servedAt) ? receivedAt : servedAt, receivedAt };
}

/** Row key: one row per WS connection, one per IP for HTTP. */
export function clientKey(event: ApiEvent): string {
	const { client_ip, transport, connection_id } = event.origin;
	return transport === 'ws' ? `${client_ip}|ws|${connection_id ?? ''}` : `${client_ip}|http`;
}

/** Row label, e.g. "10.0.0.7 · ws 3f2a" or "10.0.0.9 · http". */
export function clientLabel(event: ApiEvent): string {
	const { client_ip, transport, connection_id } = event.origin;
	if (transport === 'ws') {
		return `${client_ip} · ws ${(connection_id ?? '').slice(0, 4)}`.trimEnd();
	}
	return `${client_ip} · http`;
}

/** Number of distinct clients (timeline rows) among `events`. */
export function countClients(events: readonly ReceivedEvent[]): number {
	return new Set(events.map((e) => clientKey(e.message.event))).size;
}

/** Returns `list` plus `item`, keeping only the newest `max` entries. */
export function appendCapped<T>(list: readonly T[], item: T, max: number): T[] {
	const next = [...list, item];
	return next.length > max ? next.slice(next.length - max) : next;
}

/** Largest useful scroll-back offset for a window of `size` over `count` events. */
export function maxOffset(count: number, size: number): number {
	return Number.isFinite(size) ? Math.max(0, count - size) : 0;
}

/** The `size` events ending `offset` events before the newest (0 = follow live). */
export function visibleWindow<T>(events: readonly T[], size: number, offset: number): T[] {
	const clamped = Math.min(Math.max(0, offset), maxOffset(events.length, size));
	const end = events.length - clamped;
	const start = Number.isFinite(size) ? Math.max(0, end - size) : 0;
	return events.slice(start, end);
}

export interface Lane {
	key: string;
	label: string;
}

export interface Dot {
	id: string;
	lane: number;
	/** Horizontal position, 0–100. */
	xPct: number;
	entry: ReceivedEvent;
}

export interface MarkerPosition {
	xPct: number;
	missed: number;
}

export interface TimelineLayout {
	lanes: Lane[];
	dots: Dot[];
	markers: MarkerPosition[];
	/** Earliest and latest `served_at` in the window (ms); null when empty. */
	start: number | null;
	end: number | null;
}

/**
 * Places each event by `served_at` across the window, one lane per client in order of
 * first appearance. A window with no time span (one event, or identical timestamps)
 * is centred.
 */
export function layout(
	window: readonly ReceivedEvent[],
	markers: readonly LaggedMarker[]
): TimelineLayout {
	if (window.length === 0) return { lanes: [], dots: [], markers: [], start: null, end: null };

	const times = window.map((e) => e.servedAt);
	const start = Math.min(...times);
	const end = Math.max(...times);
	const span = end - start;
	const xOf = (t: number) => (span > 0 ? ((t - start) / span) * 100 : 50);

	const lanes: Lane[] = [];
	const laneIndex = new Map<string, number>();
	const dots: Dot[] = window.map((entry) => {
		const key = clientKey(entry.message.event);
		let lane = laneIndex.get(key);
		if (lane === undefined) {
			lane = lanes.length;
			laneIndex.set(key, lane);
			lanes.push({ key, label: clientLabel(entry.message.event) });
		}
		return { id: entry.message.id, lane, xPct: xOf(entry.servedAt), entry };
	});

	const xById = new Map(dots.map((d) => [d.id, d.xPct]));
	const placed = markers.flatMap((m) => {
		const xPct = m.afterId === null ? undefined : xById.get(m.afterId);
		return xPct === undefined ? [] : [{ xPct, missed: m.missed }];
	});

	return { lanes, dots, markers: placed, start, end };
}

/** Local wall-clock time with milliseconds, e.g. "14:02:11.120". */
export function formatClock(ms: number): string {
	const d = new Date(ms);
	const pad = (n: number, w = 2) => String(n).padStart(w, '0');
	return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${pad(d.getMilliseconds(), 3)}`;
}

/** A short duration, e.g. "320 ms", "8.8 s", "2m 03s". */
export function formatSpan(ms: number): string {
	if (ms < 1000) return `${Math.round(ms)} ms`;
	if (ms < 60_000) return `${(ms / 1000).toFixed(1)} s`;
	const secs = Math.round(ms / 1000);
	return `${Math.floor(secs / 60)}m ${String(secs % 60).padStart(2, '0')}s`;
}

/** Accessible name for a dot, e.g. "ws query 14:02:13.402, 200, 4 artifacts". */
export function dotLabel(entry: ReceivedEvent): string {
	const { event, artifacts } = entry.message;
	const result = event.error ? event.error : `${artifacts.length} artifacts`;
	return `${event.origin.transport} query ${formatClock(entry.servedAt)}, ${event.status}, ${result}`;
}
