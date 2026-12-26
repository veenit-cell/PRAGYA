<script lang="ts">
	import IntakeForm from '$lib/components/IntakeForm.svelte';
</script>

<svelte:head>
	<title>Admissions Intake — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<h1>Public Lead Intake</h1>
	<p class="muted">
		Capture synthetic student enquiries through the restricted intake route and verify masked
		allocation.
	</p>
</div>

<IntakeForm />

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
