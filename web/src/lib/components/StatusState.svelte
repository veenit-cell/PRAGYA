<script lang="ts">
	let {
		kind,
		title,
		message,
		onRetry
	}: {
		kind: 'loading' | 'empty' | 'error' | 'denied';
		title?: string;
		message: string;
		onRetry?: () => void;
	} = $props();
</script>

<div
	class={[
		'status-box',
		kind === 'loading' && 'status-loading',
		kind === 'error' && 'status-err',
		kind === 'denied' && 'status-denied'
	]}
	role={kind === 'error' || kind === 'denied' ? 'alert' : 'status'}
>
	{#if kind === 'loading'}
		<div class="skeleton-wrap" aria-hidden="true">
			<div class="skeleton-line short"></div>
			<div class="skeleton-line"></div>
			<div class="skeleton-line mid"></div>
		</div>
	{/if}
	<div class="status-row">
		<div>
			{#if title}
				<strong class="status-title">{title}</strong>
			{/if}
			<p class="status-msg">{message}</p>
		</div>
		{#if onRetry && (kind === 'error' || kind === 'denied')}
			<button type="button" class="btn btn-secondary retry-btn" onclick={onRetry}>
				Retry
			</button>
		{/if}
		{#if kind === 'denied'}
			<a class="btn btn-primary" href="/login">Sign in or review access</a>
		{/if}
	</div>
</div>

<style>
	.status-box {
		border: 1px dashed var(--border-strong);
		border-radius: 12px;
		padding: 1rem 1.1rem;
		background: var(--bg);
		color: var(--muted);
		font-size: 0.875rem;
	}

	.status-loading {
		border-style: solid;
		border-color: var(--border);
		background: var(--card);
	}

	.status-err {
		border-style: solid;
		border-color: #FECACA;
		background: var(--err-soft);
		color: var(--err);
	}

	.status-denied {
		border-style: solid;
		border-color: #FDE68A;
		background: var(--warn-soft);
		color: var(--warn);
	}

	.status-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.85rem;
		flex-wrap: wrap;
	}

	.status-title {
		display: block;
		margin-bottom: 0.2rem;
	}

	.status-msg {
		margin: 0;
	}

	.skeleton-wrap {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		margin-bottom: 0.7rem;
	}

	.skeleton-line {
		height: 11px;
		width: 100%;
		border-radius: 6px;
		background: #E2E8F0;
		animation: pulse 1.4s ease-in-out infinite;
	}

	.skeleton-line.short {
		width: 38%;
	}

	.skeleton-line.mid {
		width: 68%;
	}

	.retry-btn {
		flex-shrink: 0;
	}

	@keyframes pulse {
		0%,
		100% {
			opacity: 0.55;
		}
		50% {
			opacity: 1;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.skeleton-line {
			animation: none;
		}
	}
</style>
