<script lang="ts">
	import ManagerView from '#lib/components/ManagerView.svelte';
</script>

<svelte:head>
	<title>Manager Oversight — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<h1>Manager Workspace</h1>
	<p class="muted">
		Review aggregate admissions funnel, enrolled device status, record-level audit ledger, and
		advisory anomaly alerts.
	</p>
</div>

<ManagerView />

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
