<script lang="ts">
	import AccessPanel from '#lib/components/AccessPanel.svelte';
</script>

<svelte:head>
	<title>Access &amp; System Health — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<div>
		<h1>Access, Health &amp; Usability Metrics</h1>
		<p class="small-muted">
			Staff authentication, API health check, and in-session task completion metrics.
		</p>
	</div>
</div>

<AccessPanel />

<style>
	.page-head {
		margin-bottom: 1.25rem;
	}

	p {
		margin: 0.3rem 0 0;
		font-size: 13px;
	}
</style>
