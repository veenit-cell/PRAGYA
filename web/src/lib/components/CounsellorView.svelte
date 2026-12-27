<script lang="ts">
	import { untrack } from 'svelte';
	import {
		ApiClientError,
		dispatchChannelAction,
		fetchLeadDetail,
		fetchLeadTimeline,
		fetchLeads,
		updateLeadStage
	} from '#lib/api/client.ts';
	import LeadListPanel from '#lib/components/LeadListPanel.svelte';
	import MaskedContactCard from '#lib/components/MaskedContactCard.svelte';
	import PipelineBoard from '#lib/components/PipelineBoard.svelte';
	import TimelineComposer from '#lib/components/TimelineComposer.svelte';
	import {
		SYNTHETIC_CONSENT_BY_LEAD,
		SYNTHETIC_TASKS_BY_LEAD,
		SYNTHETIC_TIMELINE_SEED,
		scopePreviewLeadsForRole
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		DEFAULT_CLIENT_PAGE_LIMIT,
		type Channel,
		type LeadStage,
		type MaskedLead,
		type TaskSummary,
		type TimelineInteraction
	} from '#lib/types.ts';

	let leads = $state<MaskedLead[]>([]);
	let totalInScope = $state(0);
	let stageFilter = $state<LeadStage | ''>('');
	let offset = $state(0);
	let loadingList = $state(false);
	let listError = $state<string | null>(null);

	let selectedLead = $state<MaskedLead | null>(null);
	let openTasks = $state<TaskSummary[]>([]);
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
	let previewTimelineExtras = $state<Record<string, TimelineInteraction[]>>({});
	let previewTaskExtras = $state<Record<string, TaskSummary[]>>({});
	let newTaskTitle = $state('');
	let newTaskDue = $state('2026-12-28');
	let taskFeedback = $state<string | null>(null);
	let taskError = $state<string | null>(null);
	let taskStartMs = $state(Date.now());

	async function loadLeads() {
		stageFeedback = null;
		stageError = null;
		if (workspaceUi.previewMode) {
			const all = scopePreviewLeadsForRole('counsellor', workspaceUi.previewCreatedLeads).filter(
				(l) => !stageFilter || l.stage === stageFilter
			);
			totalInScope = all.length;
			leads = all.slice(offset, offset + DEFAULT_CLIENT_PAGE_LIMIT);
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
			if (res.items[0] && !res.items.some((l) => l.id === selectedLead?.id)) {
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
			const baseTasks = SYNTHETIC_TASKS_BY_LEAD[lead.id] ?? [];
			const extraTasks = previewTaskExtras[lead.id] ?? [];
			openTasks = [...extraTasks, ...baseTasks];
			taskFeedback = null;
			taskError = null;
			const extra = previewTimelineExtras[lead.id] ?? [];
			interactions = [
				...extra,
				...SYNTHETIC_TIMELINE_SEED.filter((i) => i.lead_id === lead.id)
			];
			timelineError = null;
			return;
		}

		loadingTimeline = true;
		timelineError = null;
		try {
			const detail = await fetchLeadDetail(lead.id);
			selectedLead = detail.lead;
			openTasks = detail.open_tasks;
		} catch {
			openTasks = [];
		}

		try {
			const tl = await fetchLeadTimeline(lead.id);
			interactions = tl.items;
		} catch (err) {
			interactions = [];
			if (err instanceof ApiClientError && (err.status === 404 || err.status === 501)) {
				timelineError = 'Timeline endpoint pending Phase 4 backend implementation.';
			} else if (err instanceof ApiClientError) {
				timelineError = `HTTP ${err.status}: ${err.message}`;
			} else {
				timelineError = 'Unable to load timeline.';
			}
		} finally {
			loadingTimeline = false;
		}
	}

	async function handleStageUpdate(nextStage: LeadStage) {
		if (!selectedLead) return;
		stageFeedback = null;
		stageError = null;

		if (workspaceUi.previewMode) {
			const updated = { ...selectedLead, stage: nextStage, updated_at: new Date().toISOString() };
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Preview stage updated to '${nextStage}'.`;
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
			return;
		}

		updatingStage = true;
		try {
			const updated = await updateLeadStage(selectedLead.id, nextStage);
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Stage updated to '${updated.stage}'.`;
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
			previewTimelineExtras = {
				...previewTimelineExtras,
				[selectedLead.id]: [newItem, ...(previewTimelineExtras[selectedLead.id] ?? [])]
			};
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
			actionFeedback = `Dispatched ${channel} event (${created.status}).`;
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
		} catch (err) {
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			lastFailedAction = { channel, summary, idempotencyKey };
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
			}
			timelineError =
				err instanceof ApiClientError && (err.status === 404 || err.status === 501)
					? 'Channel dispatch pending Phase 4 backend implementation.'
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

	function handleCreateFollowUp(e: SubmitEvent) {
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
		if (!workspaceUi.previewMode) {
			taskError =
				'Follow-up task creation endpoint is not yet in contracts/openapi.json (enable UI Preview to test form flow).';
			workspaceUi.recordFollowUp(Date.now() - taskStartMs, true);
			return;
		}
		const dueIso = new Date(`${newTaskDue}T10:00:00Z`).toISOString();
		const created: TaskSummary = {
			id: `preview-task-${Date.now()}`,
			title,
			status: 'open',
			due_at: dueIso
		};
		previewTaskExtras = {
			...previewTaskExtras,
			[selectedLead.id]: [created, ...(previewTaskExtras[selectedLead.id] ?? [])]
		};
		openTasks = [created, ...openTasks];
		newTaskTitle = '';
		taskFeedback = 'Follow-up task added in client preview.';
		workspaceUi.recordFollowUp(Date.now() - taskStartMs, false);
	}

	function togglePreviewTaskDone(taskId: string) {
		if (!workspaceUi.previewMode) return;
		openTasks = openTasks.map((t) =>
			t.id === taskId ? { ...t, status: t.status === 'open' ? 'completed' : 'open' } : t
		);
	}

	$effect(() => {
		// Re-load when previewMode switches
		workspaceUi.previewMode;
		untrack(() => {
			loadLeads();
		});
	});
</script>

<div class="workspace-grid">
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
			onSelectLead={selectLead}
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

	<div class="right-col">
		{#if selectedLead}
			<header class="card lead-banner">
				<div>
					<h2>{selectedLead.display_name}</h2>
					<p class="muted subtitle">{selectedLead.programme}</p>
				</div>
				<button type="button" class="btn btn-secondary" onclick={loadLeads}>Refresh</button>
			</header>

			<MaskedContactCard lead={selectedLead} />

			<PipelineBoard
				currentStage={selectedLead.stage}
				actorRole="counsellor"
				updating={updatingStage}
				statusMessage={stageFeedback}
				errorMessage={stageError}
				onUpdateStage={handleStageUpdate}
			/>

			<section class="card" aria-labelledby="tasks-heading">
				<h3 id="tasks-heading">Follow-Up Tasks ({openTasks.length})</h3>
				<form class="task-form" onsubmit={handleCreateFollowUp}>
					<div class="field task-title-field">
						<label for="followup-title">New follow-up task</label>
						<input
							id="followup-title"
							type="text"
							bind:value={newTaskTitle}
							placeholder="e.g., Call parent after scholarship PDF review"
						/>
					</div>
					<div class="field task-due-field">
						<label for="followup-due">Due date</label>
						<input id="followup-due" type="date" bind:value={newTaskDue} />
					</div>
					<button type="submit" class="btn btn-secondary">Add Follow-Up</button>
				</form>
				{#if taskFeedback}
					<p class="alert alert-ok task-alert" role="status">{taskFeedback}</p>
				{/if}
				{#if taskError}
					<p class="alert alert-warn task-alert" role="alert">{taskError}</p>
				{/if}
				{#if openTasks.length === 0}
					<p class="muted empty-tasks">No follow-up tasks recorded for this lead.</p>
				{:else}
					<ul class="task-list">
						{#each openTasks as task (task.id)}
							<li class="task-row">
								<div>
									<strong>{task.title}</strong>
									<span class="badge">{task.status}</span>
								</div>
								<div class="task-actions">
									<span class="badge">Due {new Date(task.due_at).toLocaleDateString()}</span>
									{#if workspaceUi.previewMode}
										<button
											type="button"
											class="btn btn-secondary"
											onclick={() => togglePreviewTaskDone(task.id)}
										>
											{task.status === 'open' ? 'Mark Done' : 'Reopen'}
										</button>
									{/if}
								</div>
							</li>
						{/each}
					</ul>
				{/if}
			</section>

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
		{:else}
			<div class="card empty-workspace">
				<h2>Counsellor Workspace</h2>
				<p class="muted">
					Select an assigned lead from the left panel, or sign in via Access &amp; System (or
					enable the client-only synthetic UI preview from the top bar).
				</p>
			</div>
		{/if}
	</div>
</div>

<style>
	.workspace-grid {
		display: grid;
		grid-template-columns: 340px minmax(0, 1fr);
		gap: 1.25rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.workspace-grid {
			grid-template-columns: 1fr;
		}
	}

	.right-col {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.lead-banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}

	h2 {
		margin: 0;
		font-size: 1.25rem;
	}

	h3 {
		margin: 0 0 0.65rem;
		font-size: 1rem;
	}

	.subtitle {
		margin: 0.2rem 0 0;
		font-size: 0.9rem;
	}

	.empty-tasks {
		margin: 0.75rem 0 0;
		font-size: 0.875rem;
	}

	.task-form {
		display: flex;
		align-items: flex-end;
		gap: 0.65rem;
		flex-wrap: wrap;
		margin-bottom: 0.75rem;
	}

	.task-title-field {
		flex: 1;
		min-width: 210px;
	}

	.task-due-field {
		width: 155px;
	}

	.task-alert {
		margin: 0 0 0.75rem;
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
		gap: 0.5rem;
		padding: 0.55rem 0.7rem;
		border: 1px solid var(--border);
		border-radius: 7px;
		font-size: 0.875rem;
	}

	.empty-workspace {
		padding: 2rem;
		text-align: center;
	}
</style>
