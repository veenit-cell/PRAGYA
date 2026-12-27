<script lang="ts">
	import TeamLeadView from '#lib/components/TeamLeadView.svelte';
</script>

<svelte:head>
	<title>Team Lead Queue — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<h1>Team Lead Workspace</h1>
	<p class="muted">
		Monitor team queue distribution, assign leads to team counsellors, and track follow-ups.
	</p>
</div>

<TeamLeadView />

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
