<script lang="ts">
	import AccessPanel from '#lib/components/AccessPanel.svelte';
</script>

<svelte:head>
	<title>Access &amp; System Health — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<h1>Access, Health &amp; Usability Metrics</h1>
	<p class="muted">
		Staff authentication, API health check, and in-session task completion metrics.
	</p>
</div>

<AccessPanel />

<style>
	.page-head {
		margin-bottom: 1.15rem;
	}

	h1 {
		margin: 0;
		font-size: 1.5rem;
	}

	p {
		margin: 0.25rem 0 0;
		font-size: 0.92rem;
	}
</style>
