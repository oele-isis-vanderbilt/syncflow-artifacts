<script lang="ts">
	import { Label, Input, Helper } from 'flowbite-svelte';

	// Example wrapper: Label + Input + Helper + error state as one unit.
	// Explicit props only (no ...rest passthrough), so usage stays consistent.
	interface Props {
		id: string;
		label: string;
		value?: string;
		type?: 'text' | 'email' | 'password' | 'search' | 'url' | 'number';
		placeholder?: string;
		required?: boolean;
		disabled?: boolean;
		helper?: string;
		error?: string;
	}

	let {
		id,
		label,
		value = $bindable(''),
		type = 'text',
		placeholder,
		required = false,
		disabled = false,
		helper,
		error
	}: Props = $props();

	const color = $derived(error ? ('red' as const) : undefined);
	const describedBy = $derived(error || helper ? `${id}-help` : undefined);
</script>

<div class="flex flex-col gap-2">
	<Label for={id} {color}>{label}</Label>
	<Input
		{id}
		{type}
		{placeholder}
		{required}
		{disabled}
		{color}
		bind:value
		aria-invalid={error ? true : undefined}
		aria-describedby={describedBy}
	/>
	{#if error}
		<Helper id={`${id}-help`} color="red">{error}</Helper>
	{:else if helper}
		<Helper id={`${id}-help`}>{helper}</Helper>
	{/if}
</div>
