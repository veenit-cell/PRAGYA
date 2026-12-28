<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiClientError, fetchLeads, fetchManagerAnalytics } from '#lib/api/client.ts';
	import StatusState from '#lib/components/StatusState.svelte';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import { PIPELINE_STAGES, type LeadStage, type ManagerAnalyticsResponse, type MaskedLead } from '#lib/types.ts';

	let loading = $state(true);
	let error = $state<string | null>(null);
	let leads = $state<MaskedLead[]>([]);
	let total = $state(0);
	let analytics = $state<ManagerAnalyticsResponse | null>(null);
	let stageRows = $derived(PIPELINE_STAGES.map((stage) => ({
		...stage,
		count: analytics?.stage_counts.find((row) => row.stage === stage.id)?.count ?? leads.filter((lead) => lead.stage === stage.id).length
	})));
	let sourceIsPartial = $derived(!analytics && total > leads.length);
	let activeCount = $derived(stageRows.filter((row) => row.id !== 'enrolled' && row.id !== 'closed_lost').reduce((sum, row) => sum + row.count, 0));

	async function refresh() {
		loading = true;
		error = null;
		try {
			if (workspaceUi.sessionRole === 'manager') {
				analytics = await fetchManagerAnalytics();
				total = analytics.total_leads;
			} else {
				const response = await fetchLeads({ limit: 50, offset: 0 });
				leads = response.items;
				total = response.total_in_scope;
			}
		} catch (cause) {
			if (cause instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(cause.status, cause.code, cause.message);
				error = `HTTP ${cause.status}: ${cause.message}`;
			} else {
				error = 'Unable to load your admissions overview.';
			}
		} finally {
			loading = false;
		}
	}

	onMount(() => { void refresh(); });
</script>

<section class="dashboard" aria-label="Admissions overview">
	<div class="heading-row">
		<div>
			<p class="eyebrow">{workspaceUi.sessionRole === 'manager' ? 'Institutional overview' : workspaceUi.sessionRole === 'team_lead' ? 'Team overview' : 'My admissions overview'}</p>
			<h1>Dashboard</h1>
			<p class="small-muted">{analytics ? 'Counts from the manager analytics API.' : 'Counts in your authorized lead scope.'}{sourceIsPartial ? ` Stage distribution reflects ${leads.length} loaded of ${total} leads.` : ''}</p>
		</div>
		<button type="button" class="btn btn-secondary" onclick={refresh} disabled={loading}>Refresh</button>
	</div>
	{#if loading}
		<StatusState kind="loading" message="Loading your authorized admissions data..." />
	{:else if error}
		<StatusState kind={error.startsWith('HTTP 401:') || error.startsWith('HTTP 403:') ? 'denied' : 'error'} title="Dashboard unavailable" message={error} onRetry={refresh} />
	{:else}
		<div class="summary">
			<div><span>Leads in scope</span><strong>{total}</strong></div>
			<div><span>Active stages</span><strong>{sourceIsPartial ? 'Partial' : activeCount}</strong></div>
			<div><span>Enrolled</span><strong>{sourceIsPartial ? 'Partial' : stageRows.find((row) => row.id === 'enrolled')?.count ?? 0}</strong></div>
		</div>
		<section class="card" aria-labelledby="stage-heading">
			<h2 id="stage-heading">Admissions stages</h2>
			<p class="small-muted">{sourceIsPartial ? 'Showing the current loaded page only; this is not a full aggregate.' : 'Current authorized scope.'}</p>
			<div class="stages">
				{#each stageRows as row}
					<div class="stage"><span>{row.label}</span><strong>{row.count}</strong></div>
				{/each}
			</div>
		</section>
		<nav class="module-links" aria-label="Dashboard modules">
			<a href="/leads">Open leads <span aria-hidden="true">→</span></a>
			<a href="/pipeline">Review pipeline <span aria-hidden="true">→</span></a>
			<a href="/tasks">Manage follow-ups <span aria-hidden="true">→</span></a>
			{#if workspaceUi.sessionRole === 'team_lead' || workspaceUi.sessionRole === 'manager'}<a href="/team">Team queue <span aria-hidden="true">→</span></a>{/if}
			{#if workspaceUi.sessionRole === 'manager'}<a href="/analytics">Analytics <span aria-hidden="true">→</span></a><a href="/risk">Advisory risk <span aria-hidden="true">→</span></a><a href="/audit">Audit ledger <span aria-hidden="true">→</span></a>{/if}
		</nav>
	{/if}
</section>

<style>
	.dashboard { display: grid; gap: 1.2rem; }
	.heading-row { display: flex; align-items: start; justify-content: space-between; gap: 1rem; }
	.eyebrow { margin: 0 0 .35rem; color: var(--primary-ink); font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: .08em; }
	h1, h2, p { margin: 0; }
	h2 { font-size: 1.1rem; }
	.summary { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); border: 1px solid var(--border); border-radius: var(--radius); background: var(--card); }
	.summary > div { padding: 1.1rem 1.3rem; display: grid; gap: .2rem; border-right: 1px solid var(--border); }
	.summary > div:last-child { border-right: 0; }
	.summary span { color: var(--text-muted); font-size: 12px; }
	.summary strong { font-size: 25px; font-variant-numeric: tabular-nums; }
	.stages { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: 0 2rem; margin-top: .8rem; }
	.stage { display: flex; justify-content: space-between; gap: 1rem; padding: .7rem 0; border-bottom: 1px solid var(--border); }
	.stage strong { font-variant-numeric: tabular-nums; }
	.module-links { display: grid; grid-template-columns: repeat(auto-fit,minmax(190px,1fr)); gap: .7rem; }
	.module-links a { display: flex; justify-content: space-between; padding: .85rem 1rem; border: 1px solid var(--border); border-radius: 10px; background: var(--card); color: var(--text); text-decoration: none; font-weight: 600; }
	.module-links a:hover { border-color: var(--primary); color: var(--primary-ink); }
	@media (max-width: 620px) { .summary { grid-template-columns: 1fr; } .summary > div { border-right: 0; border-bottom: 1px solid var(--border); } .summary > div:last-child { border-bottom: 0; } .stages { grid-template-columns: 1fr; } }
</style>
