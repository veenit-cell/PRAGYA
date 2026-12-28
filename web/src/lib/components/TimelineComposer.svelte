<script lang="ts">
	import StatusState from '#lib/components/StatusState.svelte';
	import {
		CHANNEL_CATALOG,
		type Channel,
		type ConsentByChannel,
		type InteractionDirection,
		type TimelineInteraction
	} from '#lib/types.ts';
	import { canDispatchChannel, consentForChannel } from '#lib/utils/channels.ts';

	let {
		leadId,
		hasPhone,
		hasEmail,
		consentByChannel = {},
		interactions,
		loading = false,
		sending = false,
		errorMessage = null,
		actionFeedback = null,
		lastFailedAction = null,
		onSendAction,
		onRetryLast
	}: {
		leadId: string;
		hasPhone: boolean;
		hasEmail: boolean;
		consentByChannel?: ConsentByChannel;
		interactions: TimelineInteraction[];
		loading?: boolean;
		sending?: boolean;
		errorMessage?: string | null;
		actionFeedback?: string | null;
		lastFailedAction?: { channel: Channel; summary: string; idempotencyKey: string } | null;
		onSendAction: (channel: Channel, summary: string, idempotencyKey?: string) => void;
		onRetryLast?: () => void;
	} = $props();

	let selectedChannel = $state<Channel>('whatsapp');
	let summaryText = $state('');
	let walkInOutcome = $state('Counselled on campus');
	let localValidationError = $state<string | null>(null);

	let filterChannel = $state<Channel | 'all'>('all');
	let filterDirection = $state<InteractionDirection | 'all'>('all');
	let sortOrder = $state<'newest' | 'oldest'>('newest');

	let activeChannelMeta = $derived(
		CHANNEL_CATALOG.find((c) => c.id === selectedChannel) ?? CHANNEL_CATALOG[0]
	);

	function channelInfo(ch: Channel) {
		return CHANNEL_CATALOG.find((c) => c.id === ch);
	}

	let activeAvailability = $derived(
		canDispatchChannel(selectedChannel, hasPhone, hasEmail, consentByChannel)
	);

	let channelCards = $derived(
		CHANNEL_CATALOG.map((ch) => ({
			...ch,
			avail: canDispatchChannel(ch.id, hasPhone, hasEmail, consentByChannel),
			consent: consentForChannel(ch.id, consentByChannel)
		}))
	);

	let filteredInteractions = $derived.by(() => {
		const list = interactions.filter(
			(item) =>
				(filterChannel === 'all' || item.channel === filterChannel) &&
				(filterDirection === 'all' || item.direction === filterDirection)
		);
		return [...list].sort((a, b) => {
			const diff = new Date(a.created_at).getTime() - new Date(b.created_at).getTime();
			return sortOrder === 'oldest' ? diff : -diff;
		});
	});

	function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!activeAvailability.ok) {
			localValidationError = activeAvailability.reason ?? 'Channel unavailable.';
			return;
		}
		const trimmed = summaryText.trim();
		if (!trimmed) {
			localValidationError = 'Enter a redacted communication summary before dispatching.';
			return;
		}
		localValidationError = null;
		const payloadSummary =
			selectedChannel === 'walk_in' ? `[${walkInOutcome}] ${trimmed}` : trimmed;
		onSendAction(selectedChannel, payloadSummary);
		summaryText = '';
	}
</script>

<section id="comms-section" class="card" aria-labelledby="timeline-heading">
	<div class="timeline-header">
		<div>
			<h3 id="timeline-heading">Unified Seven-Channel Timeline &amp; Composer</h3>
			<p class="muted caption">
				All seven channels converge on opaque lead <span class="mono">{leadId.slice(0, 8)}…</span>.
				Simulated and local sandbox events never claim live carrier delivery.
			</p>
		</div>
	</div>

	<form class="composer" onsubmit={handleSubmit}>
		<div class="channel-selector-wrap">
			<span class="selector-label" id="channel-selector-label">Select Channel</span>
			<div class="channel-grid" role="radiogroup" aria-labelledby="channel-selector-label">
				{#each channelCards as ch}
					<button
						type="button"
						role="radio"
						aria-checked={selectedChannel === ch.id}
						class={[
							'channel-pill',
							selectedChannel === ch.id && 'active',
							!ch.avail.ok && 'unavailable'
						]}
						disabled={sending}
						onclick={() => {
							selectedChannel = ch.id;
							localValidationError = null;
						}}
					>
						<span class="pill-title">{ch.label}</span>
						<span class="pill-meta">
							<span
								class={[
									'badge',
									ch.modeBadge === 'Simulated' ? 'badge-warn' : 'badge-accent'
								]}
							>
								{ch.modeBadge}
							</span>
							<span
								class={[
									'badge',
									ch.consent === 'withdrawn'
										? 'badge-err'
										: ch.consent === 'granted'
											? 'badge-ok'
											: ''
								]}
							>
				{ch.consent === 'unknown' ? 'Consent unverified' : `Consent: ${ch.consent}`}
							</span>
						</span>
					</button>
				{/each}
			</div>
		</div>

		<div class="channel-notice-bar">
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

		{#if !activeAvailability.ok}
			<StatusState
				kind="denied"
				title="Channel Unavailable"
				message={activeAvailability.reason ?? 'Channel blocked by consent or missing contact.'}
			/>
		{/if}

		{#if selectedChannel === 'walk_in'}
			<div class="field">
				<label for="walkin-outcome">Walk-in Campus Visit Outcome</label>
				<select id="walkin-outcome" bind:value={walkInOutcome} disabled={sending}>
					<option value="Counselled on campus">Counselled on campus</option>
					<option value="Documents verified">Documents verified</option>
					<option value="Parent requested follow-up">Parent requested follow-up</option>
					<option value="Campus tour completed">Campus tour completed</option>
				</select>
			</div>
		{/if}

		<div class="field">
			<label for="action-summary">
				{selectedChannel === 'walk_in'
					? 'Walk-in Desk Notes (redacted, no raw phone/email)'
					: 'Redacted message / interaction summary (no raw contacts)'}
			</label>
			<textarea
				id="action-summary"
				rows="2"
				bind:value={summaryText}
				placeholder={selectedChannel === 'walk_in'
					? 'e.g., Discussed hostel fees and scholarship deadlines at campus desk.'
					: 'e.g., Shared B.Tech scholarship criteria and scheduled follow-up.'}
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
			{#if lastFailedAction && onRetryLast}
				<button
					type="button"
					class="btn btn-secondary"
					disabled={sending}
					onclick={onRetryLast}
				>
					Retry Failed Dispatch (Idempotent)
				</button>
			{/if}
			<button
				type="submit"
				class="btn btn-primary"
				disabled={sending || !activeAvailability.ok}
			>
				{#if sending}
					Dispatching...
				{:else if selectedChannel === 'walk_in'}
					Log Walk-in Visit
				{:else}
					Send via {activeChannelMeta.label}
				{/if}
			</button>
		</div>
	</form>

	<div class="timeline-list-wrap">
		<div class="timeline-controls">
			<h4>Unified Timeline ({filteredInteractions.length} of {interactions.length})</h4>
			<div class="filter-bar">
				<div class="field compact-field">
					<label for="timeline-channel-filter">Channel</label>
					<select id="timeline-channel-filter" bind:value={filterChannel}>
						<option value="all">All 7 channels</option>
						{#each CHANNEL_CATALOG as ch}
							<option value={ch.id}>{ch.label}</option>
						{/each}
					</select>
				</div>
				<div class="field compact-field">
					<label for="timeline-direction-filter">Direction</label>
					<select id="timeline-direction-filter" bind:value={filterDirection}>
						<option value="all">All directions</option>
						<option value="inbound">Inbound</option>
						<option value="outbound">Outbound</option>
						<option value="internal">Internal</option>
					</select>
				</div>
				<div class="field compact-field">
					<label for="timeline-sort">Order</label>
					<select id="timeline-sort" bind:value={sortOrder}>
						<option value="newest">Newest first</option>
						<option value="oldest">Oldest first (chronological)</option>
					</select>
				</div>
			</div>
		</div>

		{#if loading}
			<StatusState kind="loading" message="Loading unified timeline..." />
		{:else if errorMessage}
			<StatusState kind="error" title="Timeline / Delivery Error" message={errorMessage} />
		{:else if filteredInteractions.length === 0}
			<StatusState
				kind="empty"
				message="No interactions match the selected channel or direction filter."
			/>
		{:else}
			<ul class="timeline-list" aria-label="Chronological channel interactions">
				{#each filteredInteractions as item (item.id)}
					<li
						class={[
							'timeline-item',
							item.direction === 'inbound' && 'dir-inbound',
							item.direction === 'outbound' && 'dir-outbound'
						]}
					>
						<div class="item-head">
							<div class="item-badges">
								<strong>{channelInfo(item.channel)?.label ?? item.channel}</strong>
								<span
									class={[
										'badge',
										item.direction === 'inbound'
											? 'badge-ok'
											: item.direction === 'outbound'
												? 'badge-accent'
												: ''
									]}
								>
									{item.direction}
								</span>
								<span
									class={[
										'badge',
										item.status === 'failed' ? 'badge-err' : 'badge-accent'
									]}
								>
									{item.status}
								</span>
								{#if item.is_simulated || channelInfo(item.channel)?.modeBadge === 'Simulated'}
									<span class="badge badge-warn">Simulated (No External Delivery)</span>
								{:else}
									<span class="badge badge-ok">{channelInfo(item.channel)?.modeBadge ?? 'Local'}</span>
								{/if}
							</div>
							<time class="muted ts" datetime={item.created_at}>
								{new Date(item.created_at).toLocaleString()}
							</time>
						</div>
						<p class="item-summary">{item.redacted_summary}</p>
						{#if item.provider_ref}
							<p class="muted ref-line mono">Ref: {item.provider_ref}</p>
						{/if}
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
		margin: 0;
		font-size: 0.92rem;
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
		padding: 1rem;
		border-radius: 12px;
		background: var(--bg);
		border: 1px solid var(--border);
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
	}

	.selector-label {
		display: block;
		font-size: 0.8125rem;
		font-weight: 600;
		margin-bottom: 0.45rem;
	}

	.channel-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(175px, 1fr));
		gap: 0.45rem;
	}

	.channel-pill {
		text-align: left;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 0.6rem 0.7rem;
		cursor: pointer;
		font: inherit;
		color: inherit;
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}

	.channel-pill.active {
		border-color: var(--primary);
		background: var(--primary-soft);
	}

	.channel-pill.unavailable {
		opacity: 0.78;
	}

	.pill-title {
		font-size: 0.84rem;
		font-weight: 600;
	}

	.pill-meta {
		display: flex;
		gap: 0.3rem;
		flex-wrap: wrap;
	}

	.channel-notice-bar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.notice-text {
		font-size: 0.8rem;
	}

	.composer-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.timeline-list-wrap {
		margin-top: 1.15rem;
	}

	.timeline-controls {
		display: flex;
		justify-content: space-between;
		align-items: flex-end;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 0.75rem;
	}

	.filter-bar {
		display: flex;
		gap: 0.55rem;
		flex-wrap: wrap;
	}

	.compact-field {
		min-width: 145px;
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
		border-left: 3px solid var(--border-strong);
		border-radius: 12px;
		padding: 0.8rem 0.9rem;
		background: var(--card);
	}

	.timeline-item.dir-inbound {
		border-left-color: var(--success);
	}

	.timeline-item.dir-outbound {
		border-left-color: var(--primary);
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

	.ref-line {
		margin: 0.3rem 0 0;
		font-size: 0.74rem;
	}
</style>
