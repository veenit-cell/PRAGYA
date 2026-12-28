<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		ApiClientError,
		clearDuplicateReview,
		completeLeadTask,
		createLeadTask,
		dispatchChannelAction,
		fetchLeadDetail,
		fetchLeadTimeline,
		fetchLeads,
		updateLeadStage
	} from '#lib/api/client.ts';
	import LeadListPanel from '#lib/components/LeadListPanel.svelte';
	import MaskedContactCard from '#lib/components/MaskedContactCard.svelte';
	import PipelineBoard from '#lib/components/PipelineBoard.svelte';
	import StatusState from '#lib/components/StatusState.svelte';
	import TimelineComposer from '#lib/components/TimelineComposer.svelte';
	import {
		DEMO_REFERENCE_DATE,
		PREVIEW_COUNSELLOR_ID,
		SYNTHETIC_CONSENT_BY_LEAD,
		SYNTHETIC_HISTORY_BY_LEAD,
		formatOwnerLabel
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		DEFAULT_CLIENT_PAGE_LIMIT,
		PIPELINE_STAGES,
		type Channel,
		type LeadStage,
		type MaskedLead,
		type TaskSummary,
		type TimelineInteraction
	} from '#lib/types.ts';

	type WorkspaceMode = 'all' | 'leads' | 'detail' | 'pipeline' | 'tasks' | 'communications';
	let { mode = 'all', leadId = null }: { mode?: WorkspaceMode; leadId?: string | null } = $props();

	let leads = $state<MaskedLead[]>([]);
	let totalInScope = $state(0);
	let stageFilter = $state<LeadStage | ''>('');
	let offset = $state(0);
	let loadingList = $state(false);
	let listError = $state<string | null>(null);

	let selectedLead = $state<MaskedLead | null>(null);
	let openTasks = $state<TaskSummary[]>([]);
	let duplicateReviewPending = $state(false);
	let clearingDuplicate = $state(false);
	let loadingDetail = $state(false);
	let interactions = $state<TimelineInteraction[]>([]);
	let loadingTimeline = $state(false);
	let timelineError = $state<string | null>(null);

	let updatingStage = $state(false);
	let stageFeedback = $state<string | null>(null);
	let stageError = $state<string | null>(null);

	let sendingAction = $state(false);
	let actionFeedback = $state<string | null>(null);
	let lastFailedAction = $state<{
		channel: Channel;
		summary: string;
		idempotencyKey: string;
	} | null>(null);
	let newTaskTitle = $state('');
	let newTaskDue = $state(new Date(Date.now() + 86_400_000).toISOString().slice(0, 10));
	let savingTask = $state(false);
	let completingTaskId = $state<string | null>(null);
	let taskFeedback = $state<string | null>(null);
	let taskError = $state<string | null>(null);
	let taskStartMs = $state(Date.now());

	let stageHistory = $derived(
		workspaceUi.previewMode && selectedLead
			? (SYNTHETIC_HISTORY_BY_LEAD[selectedLead.id] ?? [])
			: []
	);

	let stageCounts = $derived.by(() => {
		const counts: Partial<Record<LeadStage, number>> = {};
		for (const s of PIPELINE_STAGES) counts[s.id] = 0;
		for (const l of leads) counts[l.stage] = (counts[l.stage] ?? 0) + 1;
		return counts;
	});

	let activePipelineCount = $derived(
		leads.filter((l) => l.stage !== 'enrolled' && l.stage !== 'closed_lost').length
	);
	let openTasksCount = $derived(openTasks.filter((t) => t.status === 'open').length);

	let groupedTasks = $derived.by(() => {
		const todayPrefix = workspaceUi.previewMode
			? DEMO_REFERENCE_DATE.slice(0, 10)
			: new Date().toISOString().slice(0, 10);
		const overdue: TaskSummary[] = [];
		const today: TaskSummary[] = [];
		const upcoming: TaskSummary[] = [];
		for (const task of openTasks) {
			const day = task.due_at.slice(0, 10);
			if (task.status === 'open' && (task.is_overdue || day < todayPrefix)) {
				overdue.push(task);
			} else if (day === todayPrefix) {
				today.push(task);
			} else {
				upcoming.push(task);
			}
		}
		return [
			{ key: 'overdue', label: 'Overdue', items: overdue },
			{ key: 'today', label: 'Today', items: today },
			{ key: 'upcoming', label: 'Upcoming', items: upcoming }
		];
	});

	async function loadLeads() {
		stageFeedback = null;
		stageError = null;
		if (workspaceUi.previewMode) {
			const filtered = workspaceUi.allPreviewLeads.filter(
				(l) => l.owner_id === PREVIEW_COUNSELLOR_ID && (!stageFilter || l.stage === stageFilter)
			);
			totalInScope = filtered.length;
			leads = filtered.slice(offset, offset + DEFAULT_CLIENT_PAGE_LIMIT);
			listError = null;
			if (!selectedLead || !leads.some((l) => l.id === selectedLead?.id)) {
				if (leads[0]) await selectLead(leads[0]);
				else selectedLead = null;
			}
			return;
		}

		loadingList = true;
		listError = null;
		try {
			const res = await fetchLeads({
				limit: DEFAULT_CLIENT_PAGE_LIMIT,
				offset,
				stage: stageFilter
			});
			leads = res.items;
			totalInScope = res.total_in_scope;
			if (mode === 'detail' && leadId) {
				const target = res.items.find((lead) => lead.id === leadId) ?? (await fetchLeadDetail(leadId)).lead;
				await selectLead(target);
			} else if (mode !== 'leads' && res.items[0] && !res.items.some((l) => l.id === selectedLead?.id)) {
				await selectLead(res.items[0]);
			} else if (res.items.length === 0) {
				selectedLead = null;
			}
		} catch (err) {
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				listError = `HTTP ${err.status}: ${err.message}`;
			} else {
				listError = 'Unable to load assigned leads from backend API.';
			}
			leads = [];
			totalInScope = 0;
			selectedLead = null;
		} finally {
			loadingList = false;
		}
	}

	async function selectLead(lead: MaskedLead) {
		selectedLead = lead;
		taskStartMs = Date.now();
		stageFeedback = null;
		stageError = null;
		actionFeedback = null;
		lastFailedAction = null;

		if (workspaceUi.previewMode) {
			duplicateReviewPending = false;
			openTasks = [...(workspaceUi.previewTasksByLead[lead.id] ?? [])];
			taskFeedback = null;
			taskError = null;
			interactions = workspaceUi.allPreviewTimeline.filter((i) => i.lead_id === lead.id);
			timelineError = null;
			return;
		}

		loadingDetail = true;
		loadingTimeline = true;
		timelineError = null;
		taskError = null;
		try {
			const detail = await fetchLeadDetail(lead.id);
			selectedLead = detail.lead;
			openTasks = detail.open_tasks;
			duplicateReviewPending = Boolean(detail.duplicate_review_pending);
		} catch (err) {
			openTasks = [];
			duplicateReviewPending = false;
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				taskError = `HTTP ${err.status}: ${err.message}`;
			}
		} finally {
			loadingDetail = false;
		}

		try {
			const tl = await fetchLeadTimeline(lead.id);
			interactions = tl.items;
		} catch (err) {
			interactions = [];
			if (err instanceof ApiClientError && (err.status === 404 || err.status === 501)) {
				timelineError = 'Timeline endpoint is unavailable on this deployment.';
			} else if (err instanceof ApiClientError) {
				timelineError = `HTTP ${err.status}: ${err.message}`;
			} else {
				timelineError = 'Unable to load timeline.';
			}
		} finally {
			loadingTimeline = false;
		}
	}

	function openLead(lead: MaskedLead) {
		if (mode === 'leads' || mode === 'detail') {
			void goto(`/leads/${encodeURIComponent(lead.id)}`);
		} else {
			void selectLead(lead);
		}
	}

	async function handleStageUpdate(nextStage: LeadStage) {
		if (!selectedLead) return;
		stageFeedback = null;
		stageError = null;

		if (workspaceUi.previewMode) {
			workspaceUi.updatePreviewLeadStage(selectedLead.id, nextStage);
			const updated = { ...selectedLead, stage: nextStage, updated_at: new Date().toISOString() };
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Preview stage updated to '${nextStage}'.`;
			workspaceUi.addToast('ok', `Stage moved to ${nextStage}.`);
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
			return;
		}

		updatingStage = true;
		try {
			const updated = await updateLeadStage(selectedLead.id, nextStage);
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Stage updated to '${updated.stage}'.`;
			workspaceUi.addToast('ok', `Stage updated to ${updated.stage}.`);
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
		} catch (err) {
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			stageError =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Failed to update stage.';
		} finally {
			updatingStage = false;
		}
	}

	async function handleSendAction(channel: Channel, summary: string, existingKey?: string) {
		if (!selectedLead) return;
		actionFeedback = null;
		timelineError = null;
		const idempotencyKey = existingKey ?? crypto.randomUUID();

		if (workspaceUi.previewMode) {
			const newItem: TimelineInteraction = {
				id: `preview-${Date.now()}`,
				lead_id: selectedLead.id,
				channel,
				direction: channel === 'walk_in' ? 'internal' : 'outbound',
				status: channel === 'web_chat' || channel === 'walk_in' ? 'sent' : 'simulated_sent',
				is_simulated:
					channel === 'call' ||
					channel === 'whatsapp' ||
					channel === 'sms' ||
					channel === 'email' ||
					channel === 'video',
				redacted_summary: summary,
				provider_ref: `preview-${channel}-${Date.now()}`,
				created_at: new Date().toISOString()
			};
			workspaceUi.addPreviewInteraction(selectedLead.id, newItem);
			interactions = [newItem, ...interactions];
			lastFailedAction = null;
			actionFeedback = `Preview ${channel} interaction recorded (client-only).`;
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
			return;
		}

		sendingAction = true;
		try {
			const created = await dispatchChannelAction(selectedLead.id, {
				channel,
				summary,
				idempotency_key: idempotencyKey
			});
			interactions = [created, ...interactions];
			lastFailedAction = null;
			actionFeedback = created.is_simulated
				? `Recorded simulated ${channel} event (${created.status}); no external delivery.`
				: `Recorded ${channel} event (${created.status}).`;
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
		} catch (err) {
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			lastFailedAction = { channel, summary, idempotencyKey };
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			timelineError =
					err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Channel action endpoint is unavailable on this deployment.'
					: err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Channel dispatch failed.';
		} finally {
			sendingAction = false;
		}
	}

	function handleRetryLastAction() {
		if (!lastFailedAction) return;
		handleSendAction(
			lastFailedAction.channel,
			lastFailedAction.summary,
			lastFailedAction.idempotencyKey
		);
	}

	async function handleClearDuplicateReview() {
		if (!selectedLead || workspaceUi.previewMode) return;
		clearingDuplicate = true;
		try {
			await clearDuplicateReview(selectedLead.id);
			duplicateReviewPending = false;
			workspaceUi.addToast('ok', 'Duplicate review flag cleared.');
		} catch (err) {
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				workspaceUi.addToast('err', `HTTP ${err.status}: ${err.message}`);
			} else {
				workspaceUi.addToast('err', 'Unable to clear duplicate flag.');
			}
		} finally {
			clearingDuplicate = false;
		}
	}

	async function handleCreateFollowUp(e: SubmitEvent) {
		e.preventDefault();
		if (!selectedLead) return;
		taskFeedback = null;
		taskError = null;
		const title = newTaskTitle.trim();
		if (!title) {
			taskError = 'Enter a follow-up task title.';
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			return;
		}
		const targetDue = new Date(`${newTaskDue}T23:59:59Z`);
		if (!Number.isFinite(targetDue.getTime()) || targetDue.getTime() <= Date.now()) {
			taskError = 'Choose a future follow-up date.';
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			return;
		}
		const dueIso = targetDue.toISOString();

		if (workspaceUi.previewMode) {
			const created: TaskSummary = {
				id: `preview-task-${Date.now()}`,
				title,
				status: 'open',
				due_at: dueIso,
				assigned_to: selectedLead.owner_id ?? PREVIEW_COUNSELLOR_ID
			};
			workspaceUi.addPreviewTask(selectedLead.id, created);
			openTasks = [created, ...openTasks];
			newTaskTitle = '';
			taskFeedback = 'Follow-up task added in client preview.';
			workspaceUi.addToast('ok', 'Follow-up task created.');
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
			return;
		}

		savingTask = true;
		try {
			const created = await createLeadTask(selectedLead.id, { title, due_at: dueIso });
			openTasks = [created, ...openTasks];
			newTaskTitle = '';
			taskFeedback = 'Follow-up task created.';
			workspaceUi.addToast('ok', 'Follow-up task created.');
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
		} catch (err) {
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				taskError =
					err.status === 404 || err.status === 501
						? 'Follow-up task endpoint is unavailable on this service.'
						: `HTTP ${err.status}: ${err.message}`;
			} else {
				taskError = 'Unable to create follow-up task.';
			}
		} finally {
			savingTask = false;
		}
	}

	async function handleTaskAction(task: TaskSummary) {
		if (!selectedLead) return;
		taskFeedback = null;
		taskError = null;
		if (workspaceUi.previewMode) {
			workspaceUi.togglePreviewTask(selectedLead.id, task.id);
			openTasks = openTasks.map((t) =>
				t.id === task.id ? { ...t, status: t.status === 'open' ? 'completed' : 'open' } : t
			);
			return;
		}
		if (task.status !== 'open') return;
		completingTaskId = task.id;
		try {
			await completeLeadTask(selectedLead.id, task.id);
			openTasks = openTasks.map((t) => (t.id === task.id ? { ...t, status: 'completed' } : t));
			taskFeedback = 'Follow-up task completed.';
			workspaceUi.addToast('ok', 'Follow-up task completed.');
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
		} catch (err) {
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				taskError = `HTTP ${err.status}: ${err.message}`;
			} else {
				taskError = 'Unable to complete follow-up task.';
			}
		} finally {
			completingTaskId = null;
		}
	}

	$effect(() => {
		// Re-load when previewMode switches
		workspaceUi.previewMode;
		untrack(() => {
			loadLeads();
		});
	});
</script>

{#if mode === 'all'}
<section id="dashboard" class="kpi-strip" aria-label="Workspace metrics summary">
	<div class="card kpi-card">
		<span class="small-muted">Leads in Scope</span>
		<strong class="kpi-val">{totalInScope}</strong>
		<span class="badge badge-accent">Bounded queue</span>
	</div>
	<div class="card kpi-card">
		<span class="small-muted">Active Pipeline</span>
		<strong class="kpi-val">{activePipelineCount}</strong>
		<span class="badge badge-cyan">In counselling</span>
	</div>
	<div class="card kpi-card">
		<span class="small-muted">Open Follow-Ups</span>
		<strong class="kpi-val">{openTasksCount}</strong>
		<span class="badge">{selectedLead ? 'Selected lead' : 'No lead selected'}</span>
	</div>
	<div class="card kpi-card">
		<span class="small-muted">Timeline Events</span>
		<strong class="kpi-val">{interactions.length}</strong>
		<span class="badge">Masked log</span>
	</div>
</section>
{/if}

<div class={['workspace-grid', mode === 'leads' && 'list-only']}>
	<div class="left-col">
		<LeadListPanel
			{leads}
			{totalInScope}
			selectedLeadId={selectedLead?.id ?? null}
			{stageFilter}
			limit={DEFAULT_CLIENT_PAGE_LIMIT}
			{offset}
			loading={loadingList}
			errorMessage={listError}
			onRetry={loadLeads}
			onSelectLead={openLead}
			onFilterChange={(s) => {
				stageFilter = s;
				offset = 0;
				loadLeads();
			}}
			onPageChange={(next) => {
				offset = next;
				loadLeads();
			}}
		/>
	</div>

	{#if mode !== 'leads'}
	<div class="right-col">
		{#if selectedLead}
			<header class="card lead-banner">
				<div>
					<h2>
						{selectedLead.display_name}
						{#if duplicateReviewPending}
							<span class="badge badge-warn">Possible Duplicate</span>
						{/if}
					</h2>
					<p class="small-muted subtitle">{selectedLead.programme} · {selectedLead.source}</p>
				</div>
				<div class="banner-actions">
					{#if duplicateReviewPending && workspaceUi.sessionRole === 'manager' && !workspaceUi.previewMode}
						<button
							type="button"
							class="btn btn-secondary"
							disabled={clearingDuplicate}
							onclick={handleClearDuplicateReview}
						>
							{clearingDuplicate ? 'Clearing...' : 'Clear Duplicate'}
						</button>
					{/if}
					<button type="button" class="btn btn-secondary" onclick={loadLeads}>Refresh</button>
				</div>
			</header>

			{#if mode === 'all' || mode === 'detail'}
			<MaskedContactCard lead={selectedLead} />
			{/if}

			{#if mode === 'all' || mode === 'detail' || mode === 'pipeline'}
			<PipelineBoard
				currentStage={selectedLead.stage}
				actorRole={workspaceUi.sessionRole ?? 'counsellor'}
				{stageCounts}
				updating={updatingStage}
				statusMessage={stageFeedback}
				errorMessage={stageError}
				onUpdateStage={handleStageUpdate}
			/>
			{/if}

			{#if mode === 'all' || mode === 'detail' || mode === 'tasks'}
			<section id="tasks-section" class="card" aria-labelledby="tasks-heading">
				<h3 id="tasks-heading">Follow-Up Tasks ({openTasks.length})</h3>
				<form class="task-form" onsubmit={handleCreateFollowUp}>
					<div class="field task-title-field">
						<label for="followup-title">New follow-up task</label>
						<input
							id="followup-title"
							type="text"
							bind:value={newTaskTitle}
							placeholder="e.g., Call parent re: scholarship"
						/>
					</div>
					<div class="field task-due-field">
						<label for="followup-due">Due date</label>
						<input id="followup-due" type="date" bind:value={newTaskDue} />
					</div>
					<button type="submit" class="btn btn-primary" disabled={savingTask}>
						{savingTask ? 'Saving...' : 'Add Follow-Up'}
					</button>
				</form>
				{#if taskFeedback}
					<p class="alert alert-ok task-alert" role="status">{taskFeedback}</p>
				{/if}
				{#if taskError}
					<p class="alert alert-warn task-alert" role="alert">{taskError}</p>
				{/if}
				{#if loadingDetail}
					<StatusState kind="loading" message="Loading follow-up tasks..." />
				{:else if openTasks.length === 0}
					<p class="small-muted empty-tasks">No follow-up tasks recorded for this lead.</p>
				{:else}
					<div class="task-groups">
						{#each groupedTasks as grp}
							{#if grp.items.length > 0}
								<div class="task-group">
									<div class="group-head">
										<span class="group-title">{grp.label}</span>
										<span class={['badge', grp.key === 'overdue' ? 'badge-err' : grp.key === 'today' ? 'badge-warn' : '']}>
											{grp.items.length}
										</span>
									</div>
									<ul class="task-list">
										{#each grp.items as task (task.id)}
											<li class="task-row">
												<div>
													<strong>{task.title}</strong>
													<span class={['badge', task.status === 'completed' ? 'badge-ok' : 'badge-accent']}>
														{task.status}
													</span>
												</div>
												<div class="task-actions">
													<span class="badge">Due {new Date(task.due_at).toLocaleDateString()}</span>
													{#if workspaceUi.previewMode || task.status === 'open'}
														<button
															type="button"
															class="btn btn-secondary"
															disabled={completingTaskId === task.id}
															onclick={() => handleTaskAction(task)}
														>
															{completingTaskId === task.id
																? 'Updating...'
																: task.status === 'open'
																	? 'Mark Done'
																	: 'Reopen'}
														</button>
													{/if}
												</div>
											</li>
										{/each}
									</ul>
								</div>
							{/if}
						{/each}
					</div>
				{/if}
			</section>
			{/if}

			{#if mode === 'all' || mode === 'detail' || mode === 'communications'}
			<TimelineComposer
				leadId={selectedLead.id}
				hasPhone={Boolean(selectedLead.masked_phone)}
				hasEmail={Boolean(selectedLead.masked_email)}
				consentByChannel={workspaceUi.previewMode
					? (SYNTHETIC_CONSENT_BY_LEAD[selectedLead.id] ?? {})
					: {}}
				{interactions}
				loading={loadingTimeline}
				sending={sendingAction}
				errorMessage={timelineError}
				{actionFeedback}
				{lastFailedAction}
				onSendAction={handleSendAction}
				onRetryLast={handleRetryLastAction}
			/>
			{/if}

			{#if (mode === 'all' || mode === 'detail') && workspaceUi.previewMode && stageHistory.length > 0}
				<section class="card" aria-labelledby="history-heading">
					<div class="history-head">
						<h3 id="history-heading">Admissions Stage History ({stageHistory.length})</h3>
						<span class="badge">Simulated History Trail</span>
					</div>
					<ul class="history-list">
						{#each stageHistory as item (item.id)}
							<li>
								<strong>{item.from_stage ?? 'intake'} → {item.to_stage}</strong>
								<span class="small-muted">
									by {formatOwnerLabel(item.changed_by)} · {new Date(item.timestamp).toLocaleString()}
								</span>
								<p class="small-muted">{item.reason}</p>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		{:else}
			<div class="card empty-workspace">
				<h2>Select a lead</h2>
				<p class="small-muted">
					Choose an authorized lead from the list to view its {mode === 'pipeline' ? 'pipeline' : mode === 'tasks' ? 'follow-ups' : mode === 'communications' ? 'interaction timeline' : 'details'}.
				</p>
			</div>
		{/if}
	</div>
	{/if}
</div>

<style>
	.kpi-strip {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 1rem;
		margin-bottom: 1.25rem;
	}

	@media (max-width: 1024px) {
		.kpi-strip {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (max-width: 540px) {
		.kpi-strip {
			grid-template-columns: 1fr;
		}
	}

	.kpi-card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.45rem;
		padding: 1rem 1.15rem;
	}

	.kpi-val {
		font-size: 26px;
		font-weight: 700;
		line-height: 1.1;
		color: var(--text);
		font-variant-numeric: tabular-nums;
	}

	.workspace-grid {
		display: grid;
		grid-template-columns: 360px minmax(0, 1fr);
		gap: 1.25rem;
		align-items: start;
	}
	.workspace-grid.list-only { grid-template-columns: minmax(0, 1fr); }

	@media (max-width: 960px) {
		.workspace-grid {
			grid-template-columns: 1fr;
		}
	}

	.right-col {
		display: flex;
		flex-direction: column;
		gap: 1.15rem;
	}

	.lead-banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.banner-actions {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	h2 {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
	}

	h3 {
		margin: 0 0 0.75rem;
		font-size: 16px;
		font-weight: 600;
	}

	.subtitle {
		margin: 0.2rem 0 0;
	}

	.empty-tasks {
		margin: 0.75rem 0 0;
	}

	.history-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		margin-bottom: 0.65rem;
	}

	.history-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
	}

	.history-list li {
		padding: 0.65rem 0.75rem;
		border: 1px solid var(--border);
		border-radius: 10px;
		background: var(--bg);
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		font-size: 13px;
	}

	.history-list p {
		margin: 0;
	}

	.task-form {
		display: flex;
		align-items: flex-end;
		gap: 0.65rem;
		flex-wrap: wrap;
		margin-bottom: 0.85rem;
	}

	.task-title-field {
		flex: 1;
		min-width: 210px;
	}

	.task-due-field {
		width: 165px;
	}

	.task-alert {
		margin: 0 0 0.75rem;
	}

	.task-groups {
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
	}

	.group-head {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		margin-bottom: 0.45rem;
	}

	.group-title {
		font-size: 12px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--muted);
	}

	.task-actions {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.task-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
	}

	.task-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.65rem;
		padding: 0.65rem 0.85rem;
		border: 1px solid var(--border);
		border-radius: 12px;
		background: var(--bg);
		font-size: 14px;
		flex-wrap: wrap;
	}

	.empty-workspace {
		padding: 2.25rem;
		text-align: center;
	}
</style>
