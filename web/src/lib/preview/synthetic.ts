import rawDemoMaster from '#lib/preview/demo_master.json' with { type: 'json' };
import type {
	AuditEvent,
	Channel,
	ConsentByChannel,
	ConsentStatus,
	CourseOption,
	DemoScenarioItem,
	DeviceRecord,
	InteractionDirection,
	InteractionStatus,
	LeadStage,
	MaskedLead,
	RiskEvent,
	Role,
	SecurityIncidentRecord,
	SessionPreviewRecord,
	StaffMemberRef,
	StageHistoryEntry,
	TaskSummary,
	TimelineInteraction
} from '#lib/types.ts';

const STAGE_MAP: Record<string, LeadStage> = {
	new: 'new',
	contacted: 'contacted',
	interested: 'qualified',
	follow_up: 'counselling_scheduled',
	application_started: 'application_started',
	converted: 'enrolled',
	lost: 'closed_lost'
};

const CHANNEL_MAP: Record<string, Channel> = {
	phone: 'call',
	whatsapp: 'whatsapp',
	sms: 'sms',
	email: 'email',
	website_chat: 'web_chat',
	video_counseling: 'video',
	walk_in: 'walk_in'
};

function mapInteractionStatus(raw: string, simulated: boolean): InteractionStatus {
	const s = raw.toLowerCase();
	if (s.includes('failed') || s.includes('no_show') || s.includes('no_answer') || s.includes('busy')) {
		return 'failed';
	}
	if (s.includes('responded') || s.includes('answered')) return 'received';
	if (s.includes('delivered') || s.includes('opened') || s.includes('read')) {
		return simulated ? 'simulated_sent' : 'delivered';
	}
	return simulated ? 'simulated_sent' : 'sent';
}

function normalizeMaskedPhone(raw: string | null | undefined): string | null {
	if (!raw) return null;
	const digits = raw.replace(/\D/g, '');
	const tail = digits.slice(-3) || '000';
	return `+91-******${tail}`;
}

function normalizeMaskedEmail(raw: string | null | undefined): string | null {
	if (!raw || !raw.includes('@')) return null;
	const [local, domain] = raw.split('@');
	const head = (local[0] ?? 's').toLowerCase();
	return `${head}***@${domain}`;
}

function mapRole(raw: string): Role {
	if (raw === 'counsellor' || raw === 'team_lead' || raw === 'manager') return raw;
	return 'manager';
}

function mapConsentStatus(raw: string | undefined): ConsentStatus {
	if (raw === 'granted' || raw === 'withdrawn' || raw === 'pending') return raw;
	return 'unknown';
}

export const DEMO_META = rawDemoMaster.meta;
export const DEMO_REFERENCE_DATE = rawDemoMaster.meta.reference_date;
export const SYNTHETIC_TENANT_ID = rawDemoMaster.institutions[0]?.id ?? 'INST1';
export const TEAM_NORTH_ID = rawDemoMaster.institutions[0]?.id ?? 'INST1';
export const TEAM_SOUTH_ID = rawDemoMaster.institutions[1]?.id ?? 'INST2';
export const PREVIEW_COUNSELLOR_ID = 'u1';
export const DEMO_MASTER_BASELINE_METRICS = rawDemoMaster.dashboard_metrics;

const INST_NAME_MAP = new Map<string, string>(
	rawDemoMaster.institutions.map((i) => [i.id, i.name])
);

export const SYNTHETIC_COURSES: CourseOption[] = rawDemoMaster.courses;

export const SYNTHETIC_STAFF: StaffMemberRef[] = rawDemoMaster.users.map((u) => ({
	id: u.id,
	display_name: u.name,
	role: mapRole(u.role),
	team_id: u.role === 'manager' ? null : u.institution_id,
	team_name: INST_NAME_MAP.get(u.institution_id) ?? u.institution_id
}));

export const SYNTHETIC_LEADS: MaskedLead[] = rawDemoMaster.leads.map((l) => ({
	id: l.id,
	tenant_id: l.institution_id,
	team_id: l.institution_id,
	owner_id: l.assigned_to,
	display_name: l.name,
	programme: l.course,
	source: l.source,
	stage: STAGE_MAP[l.status] ?? 'new',
	masked_phone: normalizeMaskedPhone(l.masked_phone),
	masked_email: normalizeMaskedEmail(l.masked_email),
	created_at: l.created_at,
	updated_at: l.created_at
}));

export const SYNTHETIC_TASKS_BY_LEAD: Record<string, TaskSummary[]> = {};
for (const f of rawDemoMaster.follow_ups) {
	const mapped: TaskSummary = {
		id: f.id,
		title: f.title,
		status: f.status === 'completed' ? 'completed' : 'open',
		due_at: f.due_at,
		is_overdue: f.status === 'overdue',
		priority: f.priority,
		assigned_to: f.assigned_to
	};
	if (!SYNTHETIC_TASKS_BY_LEAD[f.lead_id]) SYNTHETIC_TASKS_BY_LEAD[f.lead_id] = [];
	SYNTHETIC_TASKS_BY_LEAD[f.lead_id].push(mapped);
}

export const SYNTHETIC_CONSENT_BY_LEAD: Record<string, ConsentByChannel> = {};
for (const rec of rawDemoMaster.consent_records) {
	const ch = CHANNEL_MAP[rec.channel];
	if (!ch) continue;
	if (!SYNTHETIC_CONSENT_BY_LEAD[rec.lead_id]) SYNTHETIC_CONSENT_BY_LEAD[rec.lead_id] = {};
	SYNTHETIC_CONSENT_BY_LEAD[rec.lead_id][ch] = mapConsentStatus(rec.status);
}

export const SYNTHETIC_TIMELINE_SEED: TimelineInteraction[] = rawDemoMaster.communications.map((c) => {
	const ch = CHANNEL_MAP[c.channel] ?? 'web_chat';
	const direction: InteractionDirection =
		c.direction === 'inbound' || c.direction === 'outbound' || c.direction === 'internal'
			? c.direction
			: 'outbound';
	return {
		id: c.id,
		lead_id: c.lead_id,
		channel: ch,
		direction: ch === 'walk_in' && direction === 'outbound' ? 'internal' : direction,
		status: mapInteractionStatus(c.delivery_status, Boolean(c.simulated)),
		is_simulated: Boolean(c.simulated),
		redacted_summary: c.content,
		provider_ref: `${c.simulated ? 'sim' : 'local'}-${ch}-${c.id}`,
		created_at: c.timestamp
	};
});

export const SYNTHETIC_HISTORY_BY_LEAD: Record<string, StageHistoryEntry[]> = {};
for (const h of rawDemoMaster.admission_history) {
	const entry: StageHistoryEntry = {
		id: h.id,
		lead_id: h.lead_id,
		from_stage: h.from_stage ? (STAGE_MAP[h.from_stage] ?? null) : null,
		to_stage: STAGE_MAP[h.to_stage] ?? 'new',
		changed_by: h.changed_by,
		timestamp: h.timestamp,
		reason: h.reason
	};
	if (!SYNTHETIC_HISTORY_BY_LEAD[h.lead_id]) SYNTHETIC_HISTORY_BY_LEAD[h.lead_id] = [];
	SYNTHETIC_HISTORY_BY_LEAD[h.lead_id].push(entry);
}

export const SYNTHETIC_DEVICES: DeviceRecord[] = rawDemoMaster.devices.map((d) => ({
	id: d.id,
	device_label: `${d.label} (${formatOwnerLabel(d.owner_user_id)})`,
	certificate_fingerprint: `sha256:sim-${d.id.toLowerCase()}-${d.owner_user_id}`,
	status: d.status === 'approved' ? 'enrolled' : 'revoked',
	enrolled_at: d.status === 'approved' ? d.registered_at : null
}));

export const SYNTHETIC_SESSIONS: SessionPreviewRecord[] = rawDemoMaster.sessions.map((s) => ({
	id: s.id,
	user_id: s.user_id,
	device_id: s.device_id,
	started_at: s.started_at,
	ended_at: s.ended_at,
	outcome:
		s.outcome === 'authorized' || s.outcome === 'denied_unregistered_device'
			? s.outcome
			: 'expired',
	ip_masked: s.ip_masked,
	simulated: Boolean(s.simulated),
	incident_id: s.incident_id
}));

export const SYNTHETIC_INCIDENTS: SecurityIncidentRecord[] = rawDemoMaster.security_incidents.map(
	(inc) => ({
		id: inc.id,
		type: inc.type,
		severity: inc.severity === 'high' || inc.severity === 'medium' ? inc.severity : 'low',
		user_id: inc.user_id,
		device_id: inc.device_id,
		lead_id: inc.lead_id,
		status:
			inc.status === 'resolved_demo' || inc.status === 'under_review' ? inc.status : 'open',
		timestamp: inc.timestamp,
		simulated: Boolean(inc.simulated),
		manager_review_by: inc.manager_review_by,
		description: inc.description,
		session_id: inc.session_id,
		audit_id: inc.audit_id
	})
);

export const SYNTHETIC_AUDIT_EVENTS: AuditEvent[] = rawDemoMaster.audit_logs.map((a) => ({
	id: a.id,
	actor_id: a.actor_user_id,
	resource_type: a.incident_id ? 'security_incident' : 'lead',
	resource_id: a.lead_id ?? a.device_id ?? a.session_id ?? a.id,
	action: a.action,
	outcome: a.outcome === 'allowed' ? 'allow' : 'deny',
	timestamp: a.timestamp,
	event_hash: `sha256:demo-${a.id.toLowerCase()}`
}));

export const SYNTHETIC_RISK_EVENTS: RiskEvent[] = rawDemoMaster.ai_insights.map((ai) => {
	const disposition: RiskEvent['disposition'] =
		ai.review_status === 'reviewed_demo'
			? 'acknowledged'
			: ai.review_status === 'dismissed_demo'
				? 'benign'
				: 'open';
	return {
		id: ai.id,
		session_id: ai.subject_user_id,
		score: ai.confidence,
		model_version: 'illustrative-simulated-preview',
		explanation: {
			insight_type: ai.type.replaceAll('_', ' '),
			label: ai.label,
			observations: ai.observations,
			explanation: ai.explanation,
			recommended_action: ai.recommended_action,
			lead_id: ai.lead_id ?? 'None'
		},
		disposition,
		created_at: ai.timestamp
	};
});

export const SYNTHETIC_DEMO_SCENARIOS: DemoScenarioItem[] = rawDemoMaster.demo_scenarios;

export function scopePreviewLeadsForRole(role: Role, extraLeads: MaskedLead[] = []): MaskedLead[] {
	const combined = [...extraLeads, ...SYNTHETIC_LEADS];
	if (role === 'manager') return combined;
	if (role === 'team_lead') {
		return combined.filter((l) => l.team_id === TEAM_NORTH_ID);
	}
	return combined.filter((l) => l.owner_id === PREVIEW_COUNSELLOR_ID);
}

export function formatOwnerLabel(ownerId: string | null): string {
	if (!ownerId) return 'Unassigned';
	return SYNTHETIC_STAFF.find((s) => s.id === ownerId)?.display_name ?? ownerId;
}
