<script lang="ts">
	import { untrack } from 'svelte';
	import {
		ApiClientError,
		fetchLeads,
		fetchManagerAudit,
		fetchManagerRisk,
		updateRiskDisposition
	} from '#lib/api/client.ts';
	import DataTable from '#lib/components/DataTable.svelte';
	import RiskReviewPanel from '#lib/components/RiskReviewPanel.svelte';
	import StatusState from '#lib/components/StatusState.svelte';
	import {
		SYNTHETIC_AUDIT_EVENTS,
		SYNTHETIC_DEVICES,
		SYNTHETIC_RISK_EVENTS,
		scopePreviewLeadsForRole
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		PIPELINE_STAGES,
		type AuditEvent,
		type DeviceRecord,
		type MaskedLead,
		type RiskEvaluationSummary,
		type RiskEvent
	} from '#lib/types.ts';

	let leads = $state<MaskedLead[]>([]);
	let totalLeads = $state<number | null>(null);
	let leadsError = $state<string | null>(null);

	let devices = $state<DeviceRecord[]>([]);
	let auditEvents = $state<AuditEvent[]>([]);
	let auditError = $state<string | null>(null);

	let riskEvents = $state<RiskEvent[]>([]);
	let riskEvaluation = $state<RiskEvaluationSummary | null>(null);
	let riskError = $state<string | null>(null);
	let updatingRiskId = $state<string | null>(null);
	let dispositionFeedback = $state<string | null>(null);
	let dispositionError = $state<string | null>(null);
	let loading = $state(false);

	function isAccessDenial(msg: string | null): boolean {
		return Boolean(msg && (msg.startsWith('HTTP 401:') || msg.startsWith('HTTP 403:')));
	}

	let funnelCounts = $derived(
		PIPELINE_STAGES.map((s) => ({
			id: s.id,
			label: s.label,
			count: leads.filter((l) => l.stage === s.id).length
		}))
	);

	async function loadManagerWorkspace() {
		dispositionFeedback = null;
		dispositionError = null;
		if (workspaceUi.previewMode) {
			leads = scopePreviewLeadsForRole('manager', workspaceUi.previewCreatedLeads);
			totalLeads = leads.length;
			leadsError = null;
			devices = SYNTHETIC_DEVICES;
			auditEvents = SYNTHETIC_AUDIT_EVENTS;
			auditError = null;
			riskEvents = SYNTHETIC_RISK_EVENTS;
			riskEvaluation = null;
			riskError = null;
			return;
		}
		devices = [];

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
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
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
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			auditError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Audit ledger endpoint pending Phase 3 backend implementation.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load audit events.';
		}

		if (riskRes.status === 'fulfilled') {
			riskEvents = riskRes.value.items;
			riskEvaluation = riskRes.value.evaluation ?? null;
		} else {
			riskEvents = [];
			riskEvaluation = null;
			const err = riskRes.reason;
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			riskError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Risk alert endpoint pending Phase 5 ML integration.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load risk alerts.';
		}

		loading = false;
	}

	async function handleRiskDisposition(id: string, disposition: RiskEvent['disposition']) {
		dispositionFeedback = null;
		dispositionError = null;
		if (workspaceUi.previewMode) {
			riskEvents = riskEvents.map((r) => (r.id === id ? { ...r, disposition } : r));
			dispositionFeedback = `Preview alert marked '${disposition}'.`;
			return;
		}

		updatingRiskId = id;
		try {
			const updated = await updateRiskDisposition(id, disposition);
			riskEvents = riskEvents.map((r) => (r.id === id ? updated : r));
			dispositionFeedback = `Alert disposition updated to '${updated.disposition}'.`;
		} catch (err) {
			dispositionError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Risk disposition endpoint pending Phase 5 backend contract.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to update risk disposition.';
		} finally {
			updatingRiskId = null;
		}
	}

	$effect(() => {
		workspaceUi.previewMode;
		untrack(() => {
			loadManagerWorkspace();
		});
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
			<StatusState
				kind={isAccessDenial(leadsError) ? 'denied' : 'error'}
				title={isAccessDenial(leadsError) ? 'Manager Access Restricted' : 'Unable to Load Funnel'}
				message={leadsError}
			/>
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
				<span class={['badge', workspaceUi.previewMode ? 'badge-accent' : 'badge-warn']}>
					{workspaceUi.previewMode ? 'Preview Fixtures' : 'Phase 3 Backend'}
				</span>
			</div>
			{#if devices.length > 0}
				<DataTable
					caption="Enrolled office device status"
					columns={[
						{ key: 'device_label', label: 'Device' },
						{ key: 'certificate_fingerprint', label: 'Cert Fingerprint', mono: true },
						{ key: 'status', label: 'Status' }
					]}
					rows={devices.map((d) => ({
						device_label: d.device_label,
						certificate_fingerprint: d.certificate_fingerprint,
						status: d.status
					}))}
				/>
			{:else}
				<StatusState
					kind="empty"
					title="Live Device Registry Pending"
					message="Device enrollment and revocation API endpoints are scheduled in Phase 3 alongside Caddy mTLS enforcement. Toggle UI Preview to inspect the device table layout."
				/>
			{/if}
		</section>

		<RiskReviewPanel
			events={riskEvents}
			evaluation={riskEvaluation}
			errorMessage={riskError}
			previewMode={workspaceUi.previewMode}
			updatingId={updatingRiskId}
			{dispositionFeedback}
			{dispositionError}
			onChangeDisposition={handleRiskDisposition}
		/>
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
			<StatusState
				kind={isAccessDenial(auditError) ? 'denied' : 'empty'}
				title={isAccessDenial(auditError) ? 'Audit Access Restricted' : 'Audit Ledger Status'}
				message={auditError}
			/>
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

	.empty-box {
		margin: 0;
		font-size: 0.875rem;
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
