<script lang="ts">
	let {
		kind,
		title,
		message
	}: {
		kind: 'loading' | 'empty' | 'error' | 'denied';
		title?: string;
		message: string;
	} = $props();
</script>

<div
	class={[
		'status-box',
		kind === 'error' && 'status-err',
		kind === 'denied' && 'status-denied'
	]}
	role={kind === 'error' || kind === 'denied' ? 'alert' : 'status'}
>
	{#if title}
		<strong class="status-title">{title}</strong>
	{/if}
	<p class="status-msg">{message}</p>
</div>

<style>
	.status-box {
		border: 1px dashed var(--border-strong);
		border-radius: 8px;
		padding: 0.95rem 1rem;
		background: var(--surface-subtle);
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.status-err {
		border-style: solid;
		border-color: #fecaca;
		background: var(--err-soft);
		color: var(--err);
	}

	.status-denied {
		border-style: solid;
		border-color: #fde68a;
		background: var(--warn-soft);
		color: var(--warn);
	}

	.status-title {
		display: block;
		margin-bottom: 0.2rem;
	}

	.status-msg {
		margin: 0;
	}
</style>
