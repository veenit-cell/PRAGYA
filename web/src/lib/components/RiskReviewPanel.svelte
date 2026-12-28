<script lang="ts">
	import StatusState from '#lib/components/StatusState.svelte';
	import { getRiskStatusBadge } from '#lib/utils/riskStatus.ts';
	import type {
		RiskDispositionUpdateValue,
		RiskEvaluationSummary,
		RiskEvent
	} from '#lib/types.ts';

	let {
		events,
		evaluation = null,
		apiConnected = false,
		loading = false,
		errorMessage = null,
		previewMode = false,
		updatingId = null,
		dispositionFeedback = null,
		dispositionError = null,
		onChangeDisposition,
		onRetry
	}: {
		events: RiskEvent[];
		evaluation?: RiskEvaluationSummary | null;
		apiConnected?: boolean;
		loading?: boolean;
		errorMessage?: string | null;
		previewMode?: boolean;
		updatingId?: string | null;
		dispositionFeedback?: string | null;
		dispositionError?: string | null;
		onChangeDisposition: (id: string, disposition: RiskDispositionUpdateValue) => void;
		onRetry?: () => void;
	} = $props();

	let dispositionFilter = $state<RiskEvent['disposition'] | 'all'>('all');
	let selectedId = $state<string | null>(null);

	let filteredEvents = $derived(
		dispositionFilter === 'all'
			? events
			: events.filter((e) => e.disposition === dispositionFilter)
	);

	let selectedEvent = $derived(
		filteredEvents.find((e) => e.id === selectedId) ?? filteredEvents[0] ?? null
	);

	let isDenied = $derived(
		Boolean(errorMessage && (errorMessage.startsWith('HTTP 401:') || errorMessage.startsWith('HTTP 403:')))
	);
	let statusBadge = $derived(getRiskStatusBadge({ apiConnected, evaluation, previewMode }));

	function readableKey(key: string): string {
		return key.replaceAll('_', ' ').replace(/\b\w/g, (letter) => letter.toUpperCase());
	}

	function readableValue(value: unknown): string {
		if (Array.isArray(value)) return value.map(readableValue).join(' · ');
		if (value && typeof value === 'object') {
			return Object.entries(value).map(([key, part]) => `${readableKey(key)}: ${readableValue(part)}`).join(', ');
		}
		if (typeof value === 'boolean') return value ? 'Yes' : 'No';
		return String(value);
	}

	function explanationRows(exp: Record<string, unknown>): Array<[string, string]> {
		return Object.entries(exp).filter(([k]) => k !== 'lead_id' && k !== 'student_id').map(([k, v]) => [
			readableKey(k),
			readableValue(v)
		]);
	}

	function formatMetric(value: number | null | undefined): string {
		if (value === null || value === undefined || Number.isNaN(value)) {
			return 'Not measured yet';
		}
		return `${(value * 100).toFixed(1)}%`;
	}
</script>

<section class="card" aria-labelledby="risk-heading">
	<div class="section-head">
		<div>
			<h2 id="risk-heading">Advisory Session Risk Review</h2>
			<p class="muted caption">
				Advisory signals for human manager review only — never triggers automatic disciplinary
				action or student scoring.
			</p>
		</div>
		<span class={['badge', statusBadge.tone === 'warn' && 'badge-warn', statusBadge.tone === 'accent' && 'badge-accent']}>
			{statusBadge.label}
		</span>
	</div>

	{#if loading}
		<StatusState kind="loading" message="Loading advisory risk queue..." />
	{:else if errorMessage}
		<StatusState
			kind={isDenied ? 'denied' : 'error'}
			title={isDenied ? 'Risk Review Access Restricted' : 'Risk Queue Status'}
			message={errorMessage}
			{onRetry}
		/>
	{:else}
		<div class="queue-controls">
			<div class="field filter-field">
				<label for="risk-disposition-filter">Filter by disposition</label>
				<select id="risk-disposition-filter" bind:value={dispositionFilter}>
					<option value="all">All alerts ({events.length})</option>
					<option value="open">Open</option>
					<option value="acknowledged">Acknowledged</option>
					<option value="benign">Benign</option>
					<option value="escalated">Escalated</option>
				</select>
			</div>
		</div>

		{#if filteredEvents.length === 0}
			<StatusState kind="empty" message="No advisory session alerts match the selected disposition." />
		{:else}
			<div class="risk-grid">
				<ul class="queue-list" aria-label="Advisory risk queue">
					{#each filteredEvents as evt (evt.id)}
						<li>
							<button
								type="button"
								class={['queue-item', selectedEvent?.id === evt.id && 'selected']}
								aria-pressed={selectedEvent?.id === evt.id}
								onclick={() => (selectedId = evt.id)}
							>
								<div class="item-top">
									<strong>Session {evt.session_id}</strong>
									<span class="badge badge-warn">Score {evt.score.toFixed(2)}</span>
								</div>
								<div class="item-meta">
									<span>Model: {evt.model_version}</span>
									<span class="badge">{evt.disposition}</span>
								</div>
							</button>
						</li>
					{/each}
				</ul>

				{#if selectedEvent}
					<div class="detail-panel" aria-live="polite">
						<div class="detail-head">
							<div>
								<h3>Observed Session Context</h3>
								<p class="muted sub">
									Model: <strong>{selectedEvent.model_version}</strong> · Logged{' '}
									{new Date(selectedEvent.created_at).toLocaleString()}
								</p>
							</div>
							<span class="badge badge-accent">{selectedEvent.disposition}</span>
						</div>

						<dl class="feature-grid">
							{#each explanationRows(selectedEvent.explanation) as [label, val]}
								<div class="feature-row">
									<dt>{label}</dt>
									<dd>{val}</dd>
								</div>
							{/each}
						</dl>

						<div class="disposition-actions" role="group" aria-label="Manager review disposition">
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'acknowledged')}
							>
								Acknowledge
							</button>
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'benign')}
							>
								Mark Benign
							</button>
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'escalated')}
							>
								Escalate for Review
							</button>
						</div>

						{#if dispositionFeedback}
							<p class="alert alert-ok feedback" role="status">{dispositionFeedback}</p>
						{/if}
						{#if dispositionError}
							<p class="alert alert-warn feedback" role="alert">{dispositionError}</p>
						{/if}
					</div>
				{/if}
			</div>
		{/if}
	{/if}

	<div class="eval-card">
		<div class="eval-head">
			<h3>Held-Out Evaluation Summary</h3>
			<span class="badge">Synthetic Evaluation Only</span>
		</div>
		<p class="muted caption">
			Synthetic held-out evaluation measures behaviour on generated session fixtures and does not
			measure production effectiveness.
		</p>
		{#if previewMode && evaluation}
			<p class="muted caption">Offline measured result from seed 20261228; the illustrative alert cards above do not come from this model run.</p>
		{/if}
		{#if evaluation}
			<dl class="eval-grid">
				<div>
					<dt>Precision</dt>
					<dd>{formatMetric(evaluation.precision)}</dd>
				</div>
				<div>
					<dt>Recall</dt>
					<dd>{formatMetric(evaluation.recall)}</dd>
				</div>
				<div>
					<dt>False Positive Rate</dt>
					<dd>{formatMetric(evaluation.false_positive_rate)}</dd>
				</div>
				<div>
					<dt>Threshold</dt>
					<dd>{evaluation.threshold !== null ? evaluation.threshold.toFixed(3) : 'Not set'}</dd>
				</div>
			</dl>
			{#if evaluation.rules_baseline_note}
				<p class="muted eval-note">{evaluation.rules_baseline_note}</p>
			{/if}
		{:else}
			<p class="muted eval-note">
				No measured evaluation metrics were returned by the live risk API. The local synthetic
				Phase 6 experiment is documented separately in `docs/ML_EVALUATION.md`.
			</p>
		{/if}
	</div>
</section>

<style>
	h2 {
		margin: 0;
		font-size: 1.1rem;
	}

	h3 {
		margin: 0;
		font-size: 0.96rem;
	}

	.section-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 0.9rem;
	}

	.caption {
		margin: 0.2rem 0 0;
		font-size: 0.8125rem;
	}

	.queue-controls {
		margin-bottom: 0.75rem;
	}

	.filter-field {
		max-width: 240px;
	}

	.risk-grid {
		display: grid;
		grid-template-columns: 270px minmax(0, 1fr);
		gap: 0.9rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.risk-grid {
			grid-template-columns: 1fr;
		}
	}

	.queue-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.queue-item {
		width: 100%;
		text-align: left;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 0.7rem 0.8rem;
		cursor: pointer;
		font: inherit;
		color: inherit;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}

	.queue-item:hover {
		background: var(--bg);
	}

	.queue-item.selected {
		background: var(--primary-soft);
		border-color: var(--primary);
	}

	.item-top,
	.item-meta {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.4rem;
		flex-wrap: wrap;
	}

	.item-meta {
		margin-top: 0.35rem;
		font-size: 0.78rem;
		color: var(--text-muted);
	}

	.detail-panel {
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 1rem;
		background: var(--bg);
	}

	.detail-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.5rem;
	}

	.sub {
		margin: 0.2rem 0 0;
		font-size: 0.78rem;
	}

	.feature-grid {
		margin: 0.85rem 0 0;
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
	}

	.feature-row {
		display: flex;
		justify-content: space-between;
		gap: 0.75rem;
		font-size: 0.84rem;
		padding-bottom: 0.35rem;
		border-bottom: 1px solid var(--border);
	}

	dt {
		text-transform: capitalize;
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		font-weight: 600;
		text-align: right;
	}

	.disposition-actions {
		margin-top: 0.85rem;
		display: flex;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.feedback {
		margin: 0.75rem 0 0;
	}

	.eval-card {
		margin-top: 1.15rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border);
	}

	.eval-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.eval-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 0.6rem;
		margin: 0.75rem 0 0;
	}

	.eval-grid dt {
		font-size: 0.72rem;
		text-transform: uppercase;
	}

	.eval-grid dd {
		text-align: left;
		margin-top: 0.15rem;
	}

	.eval-note {
		margin: 0.65rem 0 0;
		font-size: 0.82rem;
	}
</style>
