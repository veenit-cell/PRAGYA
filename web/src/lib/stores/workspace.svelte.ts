import { computePreviewDashboardMetrics } from '#lib/preview/metrics.ts';
import {
	DEMO_REFERENCE_DATE,
	SYNTHETIC_COURSES,
	SYNTHETIC_DEVICES,
	SYNTHETIC_INCIDENTS,
	SYNTHETIC_LEADS,
	SYNTHETIC_RISK_EVENTS,
	SYNTHETIC_STAFF,
	SYNTHETIC_TASKS_BY_LEAD,
	SYNTHETIC_TIMELINE_SEED
} from '#lib/preview/synthetic.ts';
import type {
	LeadStage,
	MaskedLead,
	PreviewDashboardMetrics,
	RiskEvent,
	Role,
	SecurityIncidentRecord,
	SessionStatus,
	TaskSummary,
	TimelineInteraction
} from '#lib/types.ts';

export interface TaskMetrics {
	leadCaptureDurationMs: number | null;
	leadCaptureErrors: number;
	followUpDurationMs: number | null;
	followUpErrors: number;
}

export interface UiToast {
	id: string;
	kind: 'ok' | 'warn' | 'err';
	message: string;
}

function cloneTasksByLead(): Record<string, TaskSummary[]> {
	const copy: Record<string, TaskSummary[]> = {};
	for (const [k, list] of Object.entries(SYNTHETIC_TASKS_BY_LEAD)) {
		copy[k] = list.map((t) => ({ ...t }));
	}
	return copy;
}

class WorkspaceUiState {
	/** Legacy fixture branches are inaccessible in the application runtime. */
	readonly previewMode = false;
	/** Optional sidebar search sync and collapsed desktop state (memory-only). */
	quickSearch = $state('');
	sidebarCollapsed = $state(false);
	toasts = $state<UiToast[]>([]);

	/** Shared reactive demo_master.json preview state (memory-only; resets on reload). */
	previewCreatedLeads = $state<MaskedLead[]>([]);
	previewLeadOverrides = $state<Record<string, Partial<MaskedLead>>>({});
	previewTasksByLead = $state<Record<string, TaskSummary[]>>(cloneTasksByLead());
	previewTimelineExtras = $state<Record<string, TimelineInteraction[]>>({});
	previewIncidents = $state<SecurityIncidentRecord[]>(SYNTHETIC_INCIDENTS.map((i) => ({ ...i })));
	previewRiskEvents = $state<RiskEvent[]>(SYNTHETIC_RISK_EVENTS.map((r) => ({ ...r })));

	/** In-memory staff session indicator derived strictly from API responses. */
	sessionStatus = $state<SessionStatus>('unknown');
	sessionRole = $state<Role | null>(null);
	sessionNotice = $state<string | null>(null);
	metrics = $state<TaskMetrics>({
		leadCaptureDurationMs: null,
		leadCaptureErrors: 0,
		followUpDurationMs: null,
		followUpErrors: 0
	});

	allPreviewLeads = $derived.by((): MaskedLead[] => {
		const base = SYNTHETIC_LEADS.map((lead) => {
			const ov = this.previewLeadOverrides[lead.id];
			return ov ? { ...lead, ...ov } : lead;
		});
		const created = this.previewCreatedLeads.map((lead) => {
			const ov = this.previewLeadOverrides[lead.id];
			return ov ? { ...lead, ...ov } : lead;
		});
		return [...created, ...base];
	});

	allPreviewTimeline = $derived.by((): TimelineInteraction[] => [
		...Object.values(this.previewTimelineExtras).flat(),
		...SYNTHETIC_TIMELINE_SEED
	]);

	previewDashboardMetrics = $derived.by((): PreviewDashboardMetrics =>
		computePreviewDashboardMetrics({
			referenceDate: DEMO_REFERENCE_DATE,
			leads: this.allPreviewLeads,
			tasksByLead: this.previewTasksByLead,
			communications: this.allPreviewTimeline,
			devices: SYNTHETIC_DEVICES,
			incidents: this.previewIncidents,
			staff: SYNTHETIC_STAFF
		})
	);

	get courses() {
		return SYNTHETIC_COURSES;
	}

	setSessionAuthenticated(role: Role | null, notice: string | null = null) {
		this.sessionStatus = 'authenticated';
		this.sessionRole = role;
		this.sessionNotice = notice;
	}

	clearSession(status: SessionStatus = 'unauthenticated', notice: string | null = null) {
		this.sessionStatus = status;
		this.sessionRole = null;
		this.sessionNotice = notice;
	}

	applyHttpDenial(httpStatus: number, code: string, message: string) {
		const lower = `${code} ${message}`.toLowerCase();
		if (httpStatus === 401) {
			const nextStatus: SessionStatus =
				this.sessionStatus === 'authenticated' || lower.includes('expired')
					? 'expired'
					: 'unauthenticated';
			this.clearSession(nextStatus, message);
		} else if (httpStatus === 403) {
			if (lower.includes('revoked') || lower.includes('device') || lower.includes('network')) {
				this.sessionStatus = 'revoked';
				this.sessionNotice = message;
			} else if (this.sessionStatus === 'authenticated') {
				// A route-level permission denial does not invalidate a valid staff session.
				this.sessionNotice = message;
			} else {
				this.sessionStatus = 'denied';
				this.sessionNotice = message;
			}
		}
	}

	addPreviewLead(lead: MaskedLead) {
		this.previewCreatedLeads = [lead, ...this.previewCreatedLeads];
	}

	updatePreviewLeadStage(leadId: string, stage: LeadStage) {
		const prev = this.previewLeadOverrides[leadId] ?? {};
		this.previewLeadOverrides = {
			...this.previewLeadOverrides,
			[leadId]: { ...prev, stage, updated_at: new Date().toISOString() }
		};
	}

	updatePreviewLeadOwner(leadId: string, ownerId: string) {
		const prev = this.previewLeadOverrides[leadId] ?? {};
		this.previewLeadOverrides = {
			...this.previewLeadOverrides,
			[leadId]: { ...prev, owner_id: ownerId, updated_at: new Date().toISOString() }
		};
	}

	addPreviewTask(leadId: string, task: TaskSummary) {
		const existing = this.previewTasksByLead[leadId] ?? [];
		this.previewTasksByLead = {
			...this.previewTasksByLead,
			[leadId]: [task, ...existing]
		};
	}

	togglePreviewTask(leadId: string, taskId: string) {
		const existing = this.previewTasksByLead[leadId] ?? [];
		this.previewTasksByLead = {
			...this.previewTasksByLead,
			[leadId]: existing.map((t) =>
				t.id === taskId ? { ...t, status: t.status === 'open' ? 'completed' : 'open' } : t
			)
		};
	}

	addPreviewInteraction(leadId: string, item: TimelineInteraction) {
		const existing = this.previewTimelineExtras[leadId] ?? [];
		this.previewTimelineExtras = {
			...this.previewTimelineExtras,
			[leadId]: [item, ...existing]
		};
	}

	updatePreviewIncidentStatus(
		incidentId: string,
		status: SecurityIncidentRecord['status']
	) {
		this.previewIncidents = this.previewIncidents.map((inc) =>
			inc.id === incidentId ? { ...inc, status } : inc
		);
	}

	updatePreviewRiskDisposition(
		riskId: string,
		disposition: RiskEvent['disposition']
	) {
		this.previewRiskEvents = this.previewRiskEvents.map((r) =>
			r.id === riskId ? { ...r, disposition } : r
		);
	}

	recordLeadCapture(durationMs: number, hadError: boolean) {
		this.metrics.leadCaptureDurationMs = durationMs;
		if (hadError) this.metrics.leadCaptureErrors += 1;
	}

	recordFollowUp(durationMs: number, hadError: boolean) {
		this.metrics.followUpDurationMs = durationMs;
		if (hadError) this.metrics.followUpErrors += 1;
	}

	addToast(kind: UiToast['kind'], message: string) {
		const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
		this.toasts = [{ id, kind, message }, ...this.toasts].slice(0, 4);
		if (typeof window !== 'undefined') {
			window.setTimeout(() => this.dismissToast(id), 4500);
		}
	}

	dismissToast(id: string) {
		this.toasts = this.toasts.filter((t) => t.id !== id);
	}
}

export const workspaceUi = new WorkspaceUiState();
