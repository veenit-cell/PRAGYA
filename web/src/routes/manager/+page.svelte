<script lang="ts">
	import ManagerView from '#lib/components/ManagerView.svelte';
</script>

<svelte:head>
	<title>Manager Oversight — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<div>
		<h1>Manager Workspace</h1>
		<p class="small-muted">
			Review aggregate admissions funnel, enrolled device status, record-level audit ledger, and
			advisory anomaly alerts.
		</p>
	</div>
</div>

<ManagerView />

<style>
	.page-head {
		margin-bottom: 1.25rem;
	}

	p {
		margin: 0.3rem 0 0;
		font-size: 13px;
	}
</style>
