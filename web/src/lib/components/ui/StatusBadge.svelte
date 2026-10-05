<script lang="ts">
	import { Badge } from 'flowbite-svelte';
	import type { SessionStatus } from '#lib/api/types';

	interface Props {
		status: SessionStatus;
	}

	let { status }: Props = $props();

	const colorMap: Record<SessionStatus, 'yellow' | 'green' | 'red' | 'primary' | 'purple'> = {
		queued: 'purple',
		launching: 'yellow',
		launched: 'yellow',
		running: 'green',
		stopped: 'primary',
		failed: 'red'
	};

	const color = $derived(colorMap[status] ?? 'primary');
</script>

<Badge {color}>{status}</Badge>
