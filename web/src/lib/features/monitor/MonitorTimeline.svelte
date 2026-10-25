<script lang="ts">
	import { Indicator } from 'flowbite-svelte';
	import {
		dotLabel,
		formatClock,
		formatSpan,
		type ReceivedEvent,
		type TimelineLayout
	} from './timeline';

	interface Props {
		layout: TimelineLayout;
		selectedId: string | null;
		onselect: (id: string) => void;
		/** Steps the selection to the previous (-1) or next (+1) event. */
		onstep: (direction: -1 | 1) => void;
	}

	let { layout, selectedId, onselect, onstep }: Props = $props();

	/** Errors are red; otherwise WS and HTTP get the two brand colors. */
	function dotColor(entry: ReceivedEvent): 'red' | 'primary' | 'secondary' {
		const { status, origin } = entry.message.event;
		if (status >= 400) return 'red';
		return origin.transport === 'ws' ? 'primary' : 'secondary';
	}

	/** Arrow keys step through events, unless the user is typing or moving a slider. */
	function handleKeydown(ev: KeyboardEvent) {
		if (ev.key !== 'ArrowLeft' && ev.key !== 'ArrowRight') return;
		const target = ev.target as HTMLElement | null;
		if (target?.closest('input, textarea, select, [contenteditable="true"]')) return;
		ev.preventDefault();
		onstep(ev.key === 'ArrowLeft' ? -1 : 1);
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="flex flex-col gap-2">
	{#each layout.lanes as lane, laneIndex (lane.key)}
		<div class="flex h-8 items-center">
			<div
				class="w-44 shrink-0 truncate pr-3 font-mono text-xs text-gray-700 dark:text-gray-300"
				title={lane.label}
			>
				{lane.label}
			</div>
			<div class="relative h-full flex-1 px-3">
				<!-- Padding on the parent keeps dots at 0% and 100% fully visible. -->
				<div class="relative h-full border-b border-gray-200 dark:border-gray-700">
					<!-- Drawn in every row at the same x, so the dashed lines line up across rows. -->
					{#each layout.markers as marker, i (i)}
						<div
							class="pointer-events-none absolute inset-y-0 z-10 border-l border-dashed border-gray-400 dark:border-gray-500"
							style="left: {marker.xPct}%"
						>
							{#if laneIndex === 0}
								<span
									class="ml-1 rounded bg-white px-1 text-xs whitespace-nowrap text-gray-600 dark:bg-gray-800 dark:text-gray-300"
								>
									lagged {marker.missed}
								</span>
							{/if}
						</div>
					{/each}
					{#each layout.dots.filter((d) => d.lane === laneIndex) as dot (dot.id)}
						{@const selected = dot.id === selectedId}
						<button
							type="button"
							class="absolute top-1/2 flex -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full p-1 focus:ring-2 focus:ring-primary-300 focus:outline-none dark:focus:ring-primary-800 {selected
								? 'z-20 ring-2 ring-gray-900 dark:ring-white'
								: 'hover:z-20'}"
							style="left: {dot.xPct}%"
							aria-label={dotLabel(dot.entry)}
							aria-pressed={selected}
							title={dotLabel(dot.entry)}
							onclick={() => onselect(dot.id)}
						>
							<Indicator color={dotColor(dot.entry)} size={selected ? 'lg' : 'md'} />
						</button>
					{/each}
				</div>
			</div>
		</div>
	{/each}

	{#if layout.start !== null && layout.end !== null}
		<div class="flex text-xs text-gray-600 dark:text-gray-400">
			<div class="w-44 shrink-0"></div>
			<div class="flex flex-1 justify-between px-3 font-mono">
				<span>{formatClock(layout.start)}</span>
				<span>{layout.dots.length} requests over {formatSpan(layout.end - layout.start)}</span>
				<span>{formatClock(layout.end)}</span>
			</div>
		</div>
	{/if}
</div>
