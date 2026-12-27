<script lang="ts">
	let {
		open = false,
		title,
		message,
		confirmLabel = 'Confirm',
		cancelLabel = 'Cancel',
		destructive = true,
		onConfirm,
		onCancel
	}: {
		open: boolean;
		title: string;
		message: string;
		confirmLabel?: string;
		cancelLabel?: string;
		destructive?: boolean;
		onConfirm: () => void;
		onCancel: () => void;
	} = $props();

	function handleKeydown(e: KeyboardEvent) {
		if (open && e.key === 'Escape') {
			e.preventDefault();
			onCancel();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<div class="modal-backdrop" role="presentation" onclick={onCancel}>
		<div
			class="modal-card"
			role="alertdialog"
			aria-modal="true"
			aria-labelledby="confirm-modal-title"
			aria-describedby="confirm-modal-desc"
			tabindex="-1"
			onclick={(e) => e.stopPropagation()}
			onkeydown={(e) => e.stopPropagation()}
		>
			<h3 id="confirm-modal-title">{title}</h3>
			<p id="confirm-modal-desc" class="muted">{message}</p>
			<div class="modal-actions">
				<button type="button" class="btn btn-secondary" onclick={onCancel}>
					{cancelLabel}
				</button>
				<button
					type="button"
					class={['btn', destructive ? 'btn-danger' : 'btn-primary']}
					onclick={onConfirm}
				>
					{confirmLabel}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(15, 23, 42, 0.45);
		display: grid;
		place-items: center;
		padding: 1rem;
		z-index: 200;
	}

	.modal-card {
		width: 100%;
		max-width: 440px;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 16px;
		box-shadow: var(--shadow-md);
		padding: 1.5rem;
	}

	h3 {
		margin: 0;
		font-size: 1.05rem;
		font-weight: 600;
		color: var(--text);
	}

	p {
		margin: 0.5rem 0 0;
		font-size: 0.875rem;
		line-height: 1.5;
	}

	.modal-actions {
		margin-top: 1.25rem;
		display: flex;
		justify-content: flex-end;
		gap: 0.65rem;
		flex-wrap: wrap;
	}
</style>
