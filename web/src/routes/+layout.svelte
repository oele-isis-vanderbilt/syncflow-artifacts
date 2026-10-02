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

<!-- Viewport-height shell: <main> is the single page scroller, so a page can
     instead fill its height and scroll one inner region (e.g. the artifact list). -->
<div class="flex h-dvh flex-col">
	<AppHeader />
	<main class="min-h-0 flex-1 overflow-y-auto">
		{@render children()}
	</main>
	<AppFooter />
</div>
