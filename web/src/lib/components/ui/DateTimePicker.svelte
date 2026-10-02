<script lang="ts">
	import { Label, Input, Helper } from 'flowbite-svelte';

	interface Props {
		id: string;
		label: string;
		value?: Date | null;
		helper?: string;
	}

	let { id, label, value = $bindable(null), helper }: Props = $props();

	// Convert Date to datetime-local format (YYYY-MM-DDTHH:mm)
	const inputValue = $derived(value ? value.toISOString().slice(0, 16) : '');

	function handleInput(event: Event) {
		const input = event.target as HTMLInputElement;
		value = input.value ? new Date(input.value) : null;
	}
</script>

<div class="flex flex-col gap-2">
	<Label for={id}>{label}</Label>
	<Input {id} type="datetime-local" value={inputValue} oninput={handleInput} />
	{#if helper}
		<Helper>{helper}</Helper>
	{/if}
</div>
