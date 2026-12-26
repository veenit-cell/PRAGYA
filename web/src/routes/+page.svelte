<script lang="ts">
	import CounsellorView from '$lib/components/CounsellorView.svelte';
</script>

<svelte:head>
	<title>Counsellor Workspace — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<h1>Counsellor Workspace</h1>
	<p class="muted">
		Manage assigned leads, update pipeline stages, and log seven-channel outreach using masked
		contact records.
	</p>
</div>

<CounsellorView />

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
