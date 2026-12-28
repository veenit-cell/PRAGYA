<script lang="ts">
	import { untrack } from 'svelte';
	import {
		ApiClientError,
		fetchLeads,
		fetchManagerAudit,
		fetchManagerAnalytics,
		fetchManagerRisk,
		updateRiskDisposition
	} from '#lib/api/client.ts';
	import DataTable from '#lib/components/DataTable.svelte';
	import RiskReviewPanel from '#lib/components/RiskReviewPanel.svelte';
	import { OFFLINE_SYNTHETIC_EVALUATION } from '#lib/preview/offlineEvaluation.ts';
	import StatusState from '#lib/components/StatusState.svelte';
	import {
		SYNTHETIC_AUDIT_EVENTS,
		SYNTHETIC_DEMO_SCENARIOS,
		SYNTHETIC_DEVICES,
		formatOwnerLabel
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		PIPELINE_STAGES,
		type AuditEvent,
		type DeviceRecord,
		type MaskedLead,
		type ManagerAnalyticsResponse,
		type RiskDispositionUpdateValue,
		type RiskEvaluationSummary,
		type RiskEvent
	} from '#lib/types.ts';
	import {
		isAccessDenialMessage,
		resolveAuditLedgerDisplay
	} from '#lib/utils/auditState.ts';
	let { mode = 'all' }: { mode?: 'all' | 'analytics' | 'risk' | 'audit' } = $props();

	let leads = $state<MaskedLead[]>([]);
	let totalLeads = $state<number | null>(null);
	let leadsError = $state<string | null>(null);
	let analytics = $state<ManagerAnalyticsResponse | null>(null);
	let analyticsError = $state<string | null>(null);

	let devices = $state<DeviceRecord[]>([]);
	let auditEvents = $state<AuditEvent[]>([]);
	let auditError = $state<string | null>(null);

	let riskEvents = $state<RiskEvent[]>([]);
	let riskEvaluation = $state<RiskEvaluationSummary | null>(null);
	let riskApiConnected = $state(false);
	let riskError = $state<string | null>(null);
	let updatingRiskId = $state<string | null>(null);
	let dispositionFeedback = $state<string | null>(null);
	let dispositionError = $state<string | null>(null);
	let loading = $state(false);

	function isAccessDenial(msg: string | null): boolean {
		return isAccessDenialMessage(msg);
	}
	function isValidAnalytics(value: ManagerAnalyticsResponse): boolean {
		return Number.isInteger(value.total_leads) && value.total_leads >= 0 &&
			Array.isArray(value.stage_counts) && value.stage_counts.length === PIPELINE_STAGES.length &&
			new Set(value.stage_counts.map((row) => row.stage)).size === PIPELINE_STAGES.length &&
			value.stage_counts.every((row) =>
				PIPELINE_STAGES.some((stage) => stage.id === row.stage) && Number.isInteger(row.count) && row.count >= 0
			);
	}

	let funnelCounts = $derived(
		workspaceUi.previewMode
			? workspaceUi.previewDashboardMetrics.funnel.map((f) => ({
					id: f.stage,
					label: f.label,
					count: f.count
				}))
			: PIPELINE_STAGES.map((s) => ({
					id: s.id,
					label: s.label,
					count: analytics?.stage_counts.find((row) => row.stage === s.id)?.count ?? leads.filter((l) => l.stage === s.id).length
				}))
	);
	let funnelIsPartial = $derived(!workspaceUi.previewMode && analytics === null && totalLeads !== null && leads.length < totalLeads);
	let funnelDenominator = $derived(analytics?.total_leads ?? leads.length);

	let activeAuditSlice = $derived(auditEvents.slice(0, 50));
	let auditDisplay = $derived(
		resolveAuditLedgerDisplay({
			loading,
			auditError,
			eventCount: auditEvents.length
		})
	);

	async function loadManagerWorkspace() {
		dispositionFeedback = null;
		dispositionError = null;
		if (workspaceUi.previewMode) {
			leads = workspaceUi.allPreviewLeads;
			totalLeads = leads.length;
			leadsError = null;
			analytics = null;
			analyticsError = null;
			devices = SYNTHETIC_DEVICES;
			auditEvents = SYNTHETIC_AUDIT_EVENTS;
			auditError = null;
			riskEvents = workspaceUi.previewRiskEvents;
			riskEvaluation = OFFLINE_SYNTHETIC_EVALUATION;
			riskApiConnected = false;
			riskError = null;
			return;
		}
		devices = [];

		loading = true;
		leadsError = null;
		analyticsError = null;
		auditError = null;
		riskApiConnected = false;
		riskError = null;

		const wantsFunnel = mode === 'all' || mode === 'analytics';
		const wantsAudit = mode === 'all' || mode === 'audit';
		const wantsRisk = mode === 'all' || mode === 'risk';
		const [leadsRes, analyticsRes, auditRes, riskRes] = await Promise.all([
			wantsFunnel ? Promise.allSettled([fetchLeads({ limit: 50, offset: 0 })]) : Promise.resolve(null),
			wantsFunnel ? Promise.allSettled([fetchManagerAnalytics()]) : Promise.resolve(null),
			wantsAudit ? Promise.allSettled([fetchManagerAudit(20)]) : Promise.resolve(null),
			wantsRisk ? Promise.allSettled([fetchManagerRisk()]) : Promise.resolve(null)
		]);

		if (leadsRes?.[0]?.status === 'fulfilled') {
			leads = leadsRes[0].value.items;
			totalLeads = leadsRes[0].value.total_in_scope;
		} else if (wantsFunnel) {
			leads = [];
			totalLeads = null;
			const err = leadsRes?.[0]?.status === 'rejected' ? leadsRes[0].reason : null;
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			leadsError =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Unable to load tenant funnel.';
		}

		if (analyticsRes?.[0]?.status === 'fulfilled' && isValidAnalytics(analyticsRes[0].value)) {
			analytics = analyticsRes[0].value;
			totalLeads = analytics.total_leads;
		} else if (wantsFunnel) {
			analytics = null;
			const err = analyticsRes?.[0]?.status === 'rejected' ? analyticsRes[0].reason : null;
			analyticsError = err instanceof ApiClientError
				? `Full aggregate unavailable (HTTP ${err.status}). Showing loaded records only.`
				: 'Full aggregate unavailable. Showing loaded records only.';
		}

		if (auditRes?.[0]?.status === 'fulfilled') {
			auditEvents = auditRes[0].value.items;
		} else if (wantsAudit) {
			auditEvents = [];
			const err = auditRes?.[0]?.status === 'rejected' ? auditRes[0].reason : null;
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			auditError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Audit ledger is unavailable on this service.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load audit events.';
		}

		if (riskRes?.[0]?.status === 'fulfilled') {
			riskEvents = riskRes[0].value.items;
			riskEvaluation = riskRes[0].value.evaluation ?? null;
			riskApiConnected = true;
		} else if (wantsRisk) {
			riskEvents = [];
			riskEvaluation = null;
			riskApiConnected = false;
			const err = riskRes?.[0]?.status === 'rejected' ? riskRes[0].reason : null;
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			riskError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Risk alert endpoint is unavailable on this service.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to load risk alerts.';
		}

		loading = false;
	}

	async function handleRiskDisposition(id: string, disposition: RiskDispositionUpdateValue) {
		dispositionFeedback = null;
		dispositionError = null;
		if (workspaceUi.previewMode) {
			workspaceUi.updatePreviewRiskDisposition(id, disposition);
			riskEvents = workspaceUi.previewRiskEvents;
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
					? 'Risk disposition endpoint is unavailable on this service.'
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
	{#if mode === 'all' && workspaceUi.previewMode}
		<section class="card" aria-labelledby="demo-kpis-heading">
			<div class="section-head">
				<div>
					<h2 id="demo-kpis-heading">Calculated Preview Intelligence</h2>
					<p class="muted caption">
						Metrics computed dynamically from active `demo_master.json` preview records using
						documented formulas (as of {workspaceUi.previewDashboardMetrics.reference_date}).
					</p>
				</div>
				<span class="badge badge-warn">Simulated Preview Formulas</span>
			</div>
			<div class="kpi-grid-mgr">
				<div class="funnel-cell">
					<span class="muted">Total Leads</span>
					<strong>{workspaceUi.previewDashboardMetrics.total_leads}</strong>
					<span class="small-muted">New today: {workspaceUi.previewDashboardMetrics.new_leads_today}</span>
				</div>
				<div class="funnel-cell">
					<span class="muted">Conversion Rate</span>
					<strong>{(workspaceUi.previewDashboardMetrics.conversion_rate * 100).toFixed(1)}%</strong>
					<span class="small-muted">{workspaceUi.previewDashboardMetrics.converted} enrolled</span>
				</div>
				<div class="funnel-cell">
					<span class="muted">Pending / Overdue Tasks</span>
					<strong>{workspaceUi.previewDashboardMetrics.pending_follow_ups} / {workspaceUi.previewDashboardMetrics.overdue_follow_ups}</strong>
					<span class="small-muted">Contacted: {workspaceUi.previewDashboardMetrics.contacted_leads}</span>
				</div>
				<div class="funnel-cell">
					<span class="muted">Avg Response Time</span>
					<strong>{workspaceUi.previewDashboardMetrics.avg_response_time_hours}h</strong>
					<span class="small-muted">Device compliance: {(workspaceUi.previewDashboardMetrics.device_compliance * 100).toFixed(1)}%</span>
				</div>
				<div class="funnel-cell">
					<span class="muted">Open Security Alerts</span>
					<strong>{workspaceUi.previewDashboardMetrics.security_alerts_open}</strong>
					<span class="small-muted">Scenarios: {SYNTHETIC_DEMO_SCENARIOS.length}</span>
				</div>
			</div>

			<details class="scenarios-box">
				<summary>Demo Walkthrough Scenarios ({SYNTHETIC_DEMO_SCENARIOS.length})</summary>
				<div class="scenarios-grid">
					{#each SYNTHETIC_DEMO_SCENARIOS as sc (sc.id)}
						<div class="scenario-card">
							<div class="scenario-top">
								<strong>{sc.id}: {sc.title}</strong>
								{#if sc.lead_id}
									<span class="badge">{sc.lead_id}</span>
								{/if}
							</div>
							<ul>
								{#each sc.steps as step}
									<li class="small-muted">{step}</li>
								{/each}
							</ul>
						</div>
					{/each}
				</div>
			</details>
		</section>
	{/if}

	{#if mode === 'all' || mode === 'analytics'}
	<section class="card" aria-labelledby="funnel-heading">
		<div class="section-head">
			<div>
				<h2 id="funnel-heading">{funnelIsPartial ? 'Loaded Leads Funnel' : 'Aggregate Admissions Funnel'}</h2>
				<p class="muted caption">
					{#if funnelIsPartial}
						Showing stage counts for {leads.length} loaded {leads.length === 1 ? 'lead' : 'leads'} out of {totalLeads} in scope.
					{:else if analytics}
						Server aggregate across {analytics.total_leads} tenant leads.
					{:else}
						Derived from {leads.length} fetched tenant records.
					{/if}
				</p>
				{#if analyticsError && !workspaceUi.previewMode}
					<p class="muted caption" role="status">{analyticsError}</p>
				{/if}
			</div>
			<button type="button" class="btn btn-secondary" onclick={loadManagerWorkspace} disabled={loading}>
				{loading ? 'Refreshing...' : 'Refresh Manager View'}
			</button>
		</div>

		{#if loading}
			<StatusState kind="loading" message="Loading aggregate admissions funnel..." />
		{:else if leadsError && !analytics}
			<StatusState
				kind={isAccessDenial(leadsError) ? 'denied' : 'error'}
				title={isAccessDenial(leadsError) ? 'Manager Access Restricted' : 'Unable to Load Funnel'}
				message={leadsError}
				onRetry={loadManagerWorkspace}
			/>
		{:else}
			{#if leadsError}
				<p class="muted caption" role="status">The lead list is unavailable; funnel totals below are from the manager analytics API.</p>
			{/if}
			<div class="funnel-grid">
				{#each funnelCounts as row}
					<div class="funnel-cell">
						<span class="muted">{row.label}</span>
						<strong>{row.count}</strong>
						<progress value={row.count} max={Math.max(1, funnelDenominator)} aria-label={`${row.label}: ${row.count} of ${funnelDenominator} ${analytics ? 'tenant' : 'loaded'} leads`}></progress>
					</div>
				{/each}
			</div>
		{/if}
	</section>
	{/if}

	{#if mode === 'all'}
	<section class="card" aria-labelledby="devices-heading">
		<div class="section-head">
			<div>
				<h2 id="devices-heading">Enrolled Device Approvals</h2>
				<p class="muted caption">
					Device enrollment and revocation are handled by an authorized administrator.
				</p>
			</div>
			<span class={['badge', workspaceUi.previewMode ? 'badge-accent' : 'badge-warn']}>
				{workspaceUi.previewMode ? 'Preview Fixtures' : 'Admin-managed'}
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
				title="Device directory unavailable in workspace"
				message="Ask an authorized administrator for enrollment or revocation. Device records are not available through this browser interface."
			/>
		{/if}
	</section>
	{/if}

	{#if mode === 'all' && workspaceUi.previewMode}
		<section class="card" aria-labelledby="incidents-heading">
			<div class="section-head">
				<div>
					<h2 id="incidents-heading">Security Incidents Preview ({workspaceUi.previewIncidents.length})</h2>
					<p class="muted caption">
						Simulated access-boundary incidents and device denials (`demo_master.json`). Never
						represents production enforcement.
					</p>
				</div>
				<span class="badge badge-warn">Simulated Security Scenarios</span>
			</div>
			<div class="table-wrap">
				<table>
					<thead>
						<tr>
							<th>ID</th>
							<th>Type</th>
							<th>Severity</th>
							<th>Actor / Device</th>
							<th>Status</th>
							<th>Action</th>
						</tr>
					</thead>
					<tbody>
						{#each workspaceUi.previewIncidents as inc (inc.id)}
							<tr>
								<td class="mono">{inc.id}</td>
								<td>{inc.type.replaceAll('_', ' ')}</td>
								<td>
									<span class={['badge', inc.severity === 'high' ? 'badge-err' : inc.severity === 'medium' ? 'badge-warn' : '']}>
										{inc.severity}
									</span>
								</td>
								<td>{formatOwnerLabel(inc.user_id)} · <span class="mono">{inc.device_id}</span></td>
								<td>
									<span class={['badge', inc.status === 'resolved_demo' ? 'badge-ok' : 'badge-warn']}>
										{inc.status}
									</span>
								</td>
								<td>
									<button
										type="button"
										class="btn btn-secondary btn-sm"
										onclick={() =>
											workspaceUi.updatePreviewIncidentStatus(
												inc.id,
												inc.status === 'resolved_demo' ? 'open' : 'resolved_demo'
											)}
									>
										{inc.status === 'resolved_demo' ? 'Reopen Demo' : 'Resolve Demo'}
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>
	{/if}

	{#if mode === 'all' || mode === 'risk'}
	<RiskReviewPanel
		events={riskEvents}
		evaluation={riskEvaluation}
		apiConnected={riskApiConnected}
		{loading}
		errorMessage={riskError}
		previewMode={workspaceUi.previewMode}
		updatingId={updatingRiskId}
		{dispositionFeedback}
		{dispositionError}
		onChangeDisposition={handleRiskDisposition}
		onRetry={loadManagerWorkspace}
	/>
	{/if}

	{#if mode === 'all' || mode === 'audit'}
	<section class="card" aria-labelledby="audit-heading">
		<div class="section-head">
			<div>
				<h2 id="audit-heading">Record-Level Audit Ledger ({auditEvents.length})</h2>
				<p class="muted caption">
					{#if workspaceUi.previewMode}
						Illustrative audit fixture rows; these do not prove live event recording.
					{:else}
						Showing redacted events returned by the audit API{auditEvents.length > 50 ? ' (latest 50 rows).' : '.'}
					{/if}
				</p>
			</div>
		</div>

		{#if auditDisplay.kind === 'loading'}
			<StatusState kind="loading" message={auditDisplay.message} />
		{:else if auditDisplay.kind === 'denied' || auditDisplay.kind === 'error'}
			<StatusState
				kind={auditDisplay.kind}
				title={auditDisplay.title}
				message={auditDisplay.message}
				onRetry={loadManagerWorkspace}
			/>
		{:else if auditDisplay.kind === 'empty'}
			<StatusState kind="empty" message={auditDisplay.message} />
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
						{#each activeAuditSlice as ev (ev.id)}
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
	{/if}
</div>

<style>
	.manager-stack {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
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
		grid-template-columns: repeat(2, minmax(0, 1fr));
		column-gap: 2rem;
	}

	.kpi-grid-mgr {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 0.75rem;
	}

	.btn-sm {
		min-height: 32px;
		padding: 0 0.65rem;
		font-size: 12px;
	}

	.scenarios-box {
		margin-top: 0.9rem;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border);
	}

	.scenarios-box summary {
		cursor: pointer;
		font-size: 13px;
		font-weight: 600;
		color: var(--primary);
	}

	.scenarios-grid {
		margin-top: 0.75rem;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
		gap: 0.65rem;
	}

	.scenario-card {
		border: 1px solid var(--border);
		border-radius: 10px;
		background: var(--bg);
		padding: 0.65rem 0.75rem;
	}

	.scenario-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.4rem;
		font-size: 13px;
	}

	.scenario-card ul {
		margin: 0.4rem 0 0;
		padding-left: 1rem;
	}

	.funnel-cell {
		border-bottom: 1px solid var(--border);
		padding: 0.9rem 0;
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.5rem;
		font-size: 12px;
	}

	.funnel-cell strong {
		font-size: 18px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.funnel-cell progress {
		width: 100%;
		grid-column: 1 / -1;
		height: 0.4rem;
		accent-color: var(--primary);
	}

	@media (max-width: 700px) {
		.funnel-grid { grid-template-columns: 1fr; }
	}

	.table-wrap {
		max-height: 360px;
		overflow: auto;
		border: 1px solid var(--border);
		border-radius: 12px;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13.5px;
	}

	thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--bg);
	}

	th,
	td {
		text-align: left;
		padding: 0.65rem 0.8rem;
		border-bottom: 1px solid var(--border);
	}

	tbody tr:last-child td {
		border-bottom: 0;
	}

	tbody tr:hover {
		background: var(--bg);
	}

	th {
		font-size: 12px;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--muted);
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}
</style>
