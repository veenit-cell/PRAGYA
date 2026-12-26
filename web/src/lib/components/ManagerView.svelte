<script lang="ts">
	import { onMount } from 'svelte';
	import {
		ApiClientError,
		fetchLeads,
		fetchManagerAudit,
		fetchManagerRisk
	} from '$lib/api/client';
	import {
		SYNTHETIC_AUDIT_EVENTS,
		SYNTHETIC_RISK_EVENTS,
		scopePreviewLeadsForRole
	} from '$lib/preview/synthetic';
	import { workspaceUi } from '$lib/stores/workspace.svelte';
	import {
		PIPELINE_STAGES,
		type AuditEvent,
		type MaskedLead,
		type RiskEvent
	} from '$lib/types';

	let leads = $state<MaskedLead[]>([]);
	let totalLeads = $state<number | null>(null);
	let leadsError = $state<string | null>(null);

	let auditEvents = $state<AuditEvent[]>([]);
	let auditError = $state<string | null>(null);

	let riskEvents = $state<RiskEvent[]>([]);
	let riskError = $state<string | null>(null);
	let loading = $state(false);

	let funnelCounts = $derived(
		PIPELINE_STAGES.map((s) => ({
			id: s.id,
			label: s.label,
			count: leads.filter((l) => l.stage === s.id).length
		}))
	);

	async function loadManagerWorkspace() {
		if (workspaceUi.previewMode) {
			leads = scopePreviewLeadsForRole('manager');
			totalLeads = leads.length;
			leadsError = null;
			auditEvents = SYNTHETIC_AUDIT_EVENTS;
			auditError = null;
			riskEvents = SYNTHETIC_RISK_EVENTS;
			riskError = null;
			return;
		}

		loading = true;
		leadsError = null;
		auditError = null;
		riskError = null;

		const [leadsRes, auditRes, riskRes] = await Promise.allSettled([
			fetchLeads({ limit: 50, offset: 0 }),
			fetchManagerAudit(20),
			fetchManagerRisk()
		]);

		if (leadsRes.status === 'fulfilled') {
			leads = leadsRes.value.items;
			totalLeads = leadsRes.value.total_in_scope;
		} else {
			leads = [];
			totalLeads = null;
			const err = leadsRes.reason;
			leadsError =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Unable to load tenant funnel.';
		}

		if (auditRes.status === 'fulfilled') {
			auditEvents = auditRes.value.items;
		} else {
			auditEvents = [];
			const err = auditRes.reason;
			auditError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Audit ledger endpoint pending Phase 3 backend implementation.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load audit events.';
		}

		if (riskRes.status === 'fulfilled') {
			riskEvents = riskRes.value.items;
		} else {
			riskEvents = [];
			const err = riskRes.reason;
			riskError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Risk alert endpoint pending Phase 6 ML integration.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load risk alerts.';
		}

		loading = false;
	}

	function updatePreviewDisposition(id: string, disposition: RiskEvent['disposition']) {
		riskEvents = riskEvents.map((r) => (r.id === id ? { ...r, disposition } : r));
	}

	$effect(() => {
		workspaceUi.previewMode;
		loadManagerWorkspace();
	});

	onMount(() => {
		loadManagerWorkspace();
	});
</script>

<div class="manager-stack">
	<section class="card" aria-labelledby="funnel-heading">
		<div class="section-head">
			<div>
				<h2 id="funnel-heading">Aggregate Admissions Funnel</h2>
				<p class="muted caption">
					Derived strictly from fetched tenant records ({totalLeads ?? '—'} in scope). No
					fabricated analytics.
				</p>
			</div>
			<button type="button" class="btn btn-secondary" onclick={loadManagerWorkspace} disabled={loading}>
				{loading ? 'Refreshing...' : 'Refresh Manager View'}
			</button>
		</div>

		{#if leadsError}
			<p class="alert alert-err" role="alert">{leadsError}</p>
		{:else}
			<div class="funnel-grid">
				{#each funnelCounts as row}
					<div class="funnel-cell">
						<span class="muted">{row.label}</span>
						<strong>{row.count}</strong>
					</div>
				{/each}
			</div>
		{/if}
	</section>

	<div class="two-col">
		<section class="card" aria-labelledby="devices-heading">
			<div class="section-head">
				<div>
					<h2 id="devices-heading">Enrolled Device Approvals</h2>
					<p class="muted caption">
						Office device certificates require manager enrollment and revocation control.
					</p>
				</div>
				<span class="badge badge-warn">Phase 3 Gate</span>
			</div>
			<p class="muted panel-note">
				Device enrollment and revocation API endpoints are scheduled in Phase 3 alongside Caddy
				mTLS client certificate enforcement.
			</p>
		</section>

		<section class="card" aria-labelledby="risk-heading">
			<div class="section-head">
				<div>
					<h2 id="risk-heading">Advisory Risk Review Alerts</h2>
					<p class="muted caption">
						Alerts are advisory for manager review only — never automatic disciplinary decisions.
					</p>
				</div>
			</div>

			{#if riskError}
				<p class="alert" role="status">{riskError}</p>
			{:else if riskEvents.length === 0}
				<p class="muted empty-box">No open anomaly alerts recorded.</p>
			{:else}
				<ul class="list-stack">
					{#each riskEvents as evt (evt.id)}
						<li class="item-card">
							<div class="item-top">
								<strong>Session {evt.session_id}</strong>
								<span class="badge badge-warn">Score: {evt.score.toFixed(2)}</span>
							</div>
							<p class="muted meta-line">
								Model: {evt.model_version} · Disposition: <strong>{evt.disposition}</strong>
							</p>
							{#if workspaceUi.previewMode}
								<div class="disposition-row">
									<button
										type="button"
										class="btn btn-secondary"
										onclick={() => updatePreviewDisposition(evt.id, 'acknowledged')}
									>
										Acknowledge
									</button>
									<button
										type="button"
										class="btn btn-secondary"
										onclick={() => updatePreviewDisposition(evt.id, 'benign')}
									>
										Mark Benign
									</button>
								</div>
							{/if}
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	</div>

	<section class="card" aria-labelledby="audit-heading">
		<div class="section-head">
			<div>
				<h2 id="audit-heading">Record-Level Audit Ledger</h2>
				<p class="muted caption">
					Every masked lead view, allow/deny policy check, and hash-chained event is recorded.
				</p>
			</div>
		</div>

		{#if auditError}
			<p class="alert" role="status">{auditError}</p>
		{:else if auditEvents.length === 0}
			<p class="muted empty-box">No audit events returned.</p>
		{:else}
			<div class="table-wrap">
				<table>
					<thead>
						<tr>
							<th>Timestamp</th>
							<th>Action</th>
							<th>Resource</th>
							<th>Outcome</th>
							<th>Event Hash</th>
						</tr>
					</thead>
					<tbody>
						{#each auditEvents as ev (ev.id)}
							<tr>
								<td>{new Date(ev.timestamp).toLocaleString()}</td>
								<td class="mono">{ev.action}</td>
								<td class="mono">{ev.resource_type} ({ev.resource_id?.slice(0, 8) ?? '—'})</td>
								<td>
									<span
										class={[
											'badge',
											ev.outcome === 'allow' && 'badge-ok',
											ev.outcome === 'deny' && 'badge-err'
										]}
									>
										{ev.outcome}
									</span>
								</td>
								<td class="mono">{ev.event_hash}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	</section>
</div>

<style>
	.manager-stack {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.two-col {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 1.25rem;
	}

	@media (max-width: 900px) {
		.two-col {
			grid-template-columns: 1fr;
		}
	}

	.section-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 1rem;
		margin-bottom: 0.9rem;
		flex-wrap: wrap;
	}

	h2 {
		margin: 0;
		font-size: 1.1rem;
	}

	.caption {
		margin: 0.2rem 0 0;
		font-size: 0.8125rem;
	}

	.funnel-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(125px, 1fr));
		gap: 0.6rem;
	}

	.funnel-cell {
		border: 1px solid var(--border);
		border-radius: 8px;
		padding: 0.65rem 0.75rem;
		background: var(--surface-subtle);
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		font-size: 0.8rem;
	}

	.funnel-cell strong {
		font-size: 1.2rem;
	}

	.panel-note,
	.empty-box {
		margin: 0;
		font-size: 0.875rem;
	}

	.list-stack {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.item-card {
		border: 1px solid var(--border);
		border-radius: 8px;
		padding: 0.75rem;
	}

	.item-top {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
	}

	.meta-line {
		margin: 0.35rem 0 0;
		font-size: 0.8rem;
	}

	.disposition-row {
		margin-top: 0.6rem;
		display: flex;
		gap: 0.5rem;
	}

	.table-wrap {
		overflow-x: auto;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 0.84rem;
	}

	th,
	td {
		text-align: left;
		padding: 0.55rem 0.65rem;
		border-bottom: 1px solid var(--border);
	}

	th {
		font-size: 0.75rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}
</style>
