<script lang="ts">
	import {
		CHANNEL_CATALOG,
		type Channel,
		type TimelineInteraction
	} from '$lib/types';

	let {
		leadId,
		interactions,
		loading = false,
		sending = false,
		errorMessage = null,
		actionFeedback = null,
		onSendAction
	}: {
		leadId: string;
		interactions: TimelineInteraction[];
		loading?: boolean;
		sending?: boolean;
		errorMessage?: string | null;
		actionFeedback?: string | null;
		onSendAction: (channel: Channel, summary: string) => void;
	} = $props();

	let selectedChannel = $state<Channel>('whatsapp');
	let summaryText = $state('');
	let localValidationError = $state<string | null>(null);

	let activeChannelMeta = $derived(
		CHANNEL_CATALOG.find((c) => c.id === selectedChannel) ?? CHANNEL_CATALOG[0]
	);

	function channelInfo(ch: Channel) {
		return CHANNEL_CATALOG.find((c) => c.id === ch);
	}

	function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		const trimmed = summaryText.trim();
		if (!trimmed) {
			localValidationError = 'Enter a redacted communication summary before dispatching.';
			return;
		}
		localValidationError = null;
		onSendAction(selectedChannel, trimmed);
		summaryText = '';
	}
</script>

<section class="card" aria-labelledby="timeline-heading">
	<div class="timeline-header">
		<div>
			<h3 id="timeline-heading">Unified Seven-Channel Timeline &amp; Composer</h3>
			<p class="muted caption">
				All seven channels converge on opaque lead <span class="mono">{leadId.slice(0, 8)}…</span>.
				Simulated channels are explicitly labeled.
			</p>
		</div>
	</div>

	<form class="composer" onsubmit={handleSubmit}>
		<div class="composer-top">
			<div class="field channel-select">
				<label for="channel-select">Channel</label>
				<select id="channel-select" bind:value={selectedChannel} disabled={sending}>
					{#each CHANNEL_CATALOG as ch}
						<option value={ch.id}>{ch.label} ({ch.modeBadge})</option>
					{/each}
				</select>
			</div>
			<div class="channel-notice">
				<span
					class={[
						'badge',
						activeChannelMeta.modeBadge === 'Simulated' ? 'badge-warn' : 'badge-accent'
					]}
				>
					{activeChannelMeta.modeBadge}
				</span>
				<span class="muted notice-text">{activeChannelMeta.description}</span>
			</div>
		</div>

		<div class="field">
			<label for="action-summary">Redacted message / interaction summary (no raw contacts)</label>
			<textarea
				id="action-summary"
				rows="2"
				bind:value={summaryText}
				placeholder="e.g., Shared B.Tech scholarship criteria and scheduled follow-up."
				disabled={sending}
			></textarea>
		</div>

		{#if localValidationError}
			<p class="alert alert-err" role="alert">{localValidationError}</p>
		{/if}
		{#if actionFeedback}
			<p class="alert alert-ok" role="status">{actionFeedback}</p>
		{/if}

		<div class="composer-actions">
			<button type="submit" class="btn btn-primary" disabled={sending}>
				{sending ? 'Dispatching...' : `Send via ${activeChannelMeta.label}`}
			</button>
		</div>
	</form>

	<div class="timeline-list-wrap">
		<h4>Interaction History ({interactions.length})</h4>
		{#if loading}
			<p class="muted empty-state" role="status">Loading unified timeline...</p>
		{:else if errorMessage}
			<p class="alert alert-err" role="alert">{errorMessage}</p>
		{:else if interactions.length === 0}
			<p class="muted empty-state">
				No interactions logged yet for this lead. Dispatch a channel action above to record an
				event.
			</p>
		{:else}
			<ul class="timeline-list">
				{#each interactions as item (item.id)}
					<li class="timeline-item">
						<div class="item-head">
							<div class="item-badges">
								<strong>{channelInfo(item.channel)?.label ?? item.channel}</strong>
								<span class="badge">{item.direction}</span>
								<span class="badge badge-accent">{item.status}</span>
								{#if item.is_simulated || channelInfo(item.channel)?.modeBadge === 'Simulated'}
									<span class="badge badge-warn">Simulated</span>
								{:else}
									<span class="badge badge-ok">{channelInfo(item.channel)?.modeBadge ?? 'Local'}</span>
								{/if}
							</div>
							<time class="muted ts" datetime={item.created_at}>
								{new Date(item.created_at).toLocaleString()}
							</time>
						</div>
						<p class="item-summary">{item.redacted_summary}</p>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</section>

<style>
	h3 {
		margin: 0;
		font-size: 1rem;
	}

	h4 {
		margin: 0 0 0.65rem;
		font-size: 0.9rem;
	}

	.caption {
		margin: 0.2rem 0 0;
		font-size: 0.8125rem;
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}

	.composer {
		margin-top: 0.9rem;
		padding: 0.95rem;
		border-radius: 8px;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.composer-top {
		display: flex;
		align-items: flex-end;
		gap: 0.9rem;
		flex-wrap: wrap;
	}

	.channel-select {
		min-width: 230px;
	}

	.channel-notice {
		flex: 1;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
		padding-bottom: 0.35rem;
	}

	.notice-text {
		font-size: 0.8rem;
	}

	.composer-actions {
		display: flex;
		justify-content: flex-end;
	}

	.timeline-list-wrap {
		margin-top: 1.1rem;
	}

	.timeline-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}

	.timeline-item {
		border: 1px solid var(--border);
		border-radius: 8px;
		padding: 0.75rem 0.85rem;
		background: var(--surface);
	}

	.item-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.item-badges {
		display: flex;
		align-items: center;
		gap: 0.4rem;
		flex-wrap: wrap;
		font-size: 0.875rem;
	}

	.ts {
		font-size: 0.75rem;
	}

	.item-summary {
		margin: 0.45rem 0 0;
		font-size: 0.875rem;
	}

	.empty-state {
		margin: 0;
		padding: 1rem;
		border: 1px dashed var(--border-strong);
		border-radius: 8px;
		text-align: center;
		font-size: 0.85rem;
	}
</style>
