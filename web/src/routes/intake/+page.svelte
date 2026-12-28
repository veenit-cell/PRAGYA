<script lang="ts">
	import IntakeForm from '#lib/components/IntakeForm.svelte';
</script>

<svelte:head>
	<title>Admissions Intake — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<div>
		<h1>Public Lead Intake</h1>
		<p class="small-muted">
			Capture synthetic student enquiries through the restricted intake route and verify masked
			allocation without retaining raw identifiers in the browser.
		</p>
	</div>
	<span class="badge badge-accent">POST /intake · Masked Vault</span>
</div>

<IntakeForm />

<style>
	.page-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
		margin-bottom: 1.25rem;
	}

	p {
		margin: 0.3rem 0 0;
		font-size: 13px;
	}
</style>
