<script lang="ts">
	import CounsellorView from '#lib/components/CounsellorView.svelte';
</script>

<svelte:head>
	<title>Counsellor Workspace — PRAGYA CRM</title>
</svelte:head>

<div class="page-head">
	<div>
		<h1>Counsellor Workspace</h1>
		<p class="small-muted">
			Manage assigned leads, update pipeline stages, and log seven-channel outreach using masked
			contact records.
		</p>
	</div>
</div>

<CounsellorView />

<style>
	.page-head {
		margin-bottom: 1.25rem;
	}

	p {
		margin: 0.3rem 0 0;
		font-size: 13px;
	}
</style>
