<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import AppHeader from '#lib/components/ui/AppHeader.svelte';
	import AppFooter from '#lib/components/ui/AppFooter.svelte';

	let { children } = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

<div class="flex min-h-screen flex-col">
	<AppHeader />
	<main class="flex-grow">
		{@render children()}
	</main>
	<AppFooter />
</div>
