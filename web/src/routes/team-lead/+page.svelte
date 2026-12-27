<script lang="ts">
	import TeamLeadView from '#lib/components/TeamLeadView.svelte';
</script>

<svelte:head>
	<title>Team Lead Queue — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<div>
		<h1>Team Lead Workspace</h1>
		<p class="small-muted">
			Monitor team queue distribution, assign leads to team counsellors, and track follow-ups.
		</p>
	</div>
</div>

<TeamLeadView />

<style>
	.page-head {
		margin-bottom: 1.25rem;
	}

	p {
		margin: 0.3rem 0 0;
		font-size: 13px;
	}
</style>
