export type Role = 'counsellor' | 'team_lead' | 'manager';

export type LeadStage =
	| 'new'
	| 'contacted'
	| 'qualified'
	| 'counselling_scheduled'
	| 'application_started'
	| 'enrolled'
	| 'closed_lost';

export type Channel =
	| 'call'
	| 'whatsapp'
	| 'sms'
	| 'email'
	| 'web_chat'
	| 'video'
	| 'walk_in';

export type InteractionDirection = 'inbound' | 'outbound' | 'internal';

export type InteractionStatus =
	| 'queued'
	| 'simulated_sent'
	| 'sent'
	| 'delivered'
	| 'received'
	| 'failed'
	| 'ambiguous';

export interface StageMeta {
	id: LeadStage;
	label: string;
	nextStages: LeadStage[];
}

export const PIPELINE_STAGES: StageMeta[] = [
	{ id: 'new', label: 'New', nextStages: ['contacted', 'qualified', 'closed_lost'] },
	{
		id: 'contacted',
		label: 'Contacted',
		nextStages: ['qualified', 'counselling_scheduled', 'closed_lost']
	},
	{
		id: 'qualified',
		label: 'Qualified',
		nextStages: ['counselling_scheduled', 'application_started', 'closed_lost']
	},
	{
		id: 'counselling_scheduled',
		label: 'Counselling Scheduled',
		nextStages: ['application_started', 'enrolled', 'closed_lost']
	},
	{
		id: 'application_started',
		label: 'Application Started',
		nextStages: ['enrolled', 'closed_lost']
	},
	{ id: 'enrolled', label: 'Enrolled', nextStages: [] },
	{ id: 'closed_lost', label: 'Closed Lost', nextStages: ['contacted'] }
];

export interface ChannelMeta {
	id: Channel;
	label: string;
	modeBadge: 'Simulated' | 'Local Sandbox' | 'Native Local' | 'Manual Form';
	description: string;
}

export const CHANNEL_CATALOG: ChannelMeta[] = [
	{
		id: 'call',
		label: 'Voice Call',
		modeBadge: 'Simulated',
		description: 'Simulated call lifecycle; gateway masks destination.'
	},
	{
		id: 'whatsapp',
		label: 'WhatsApp',
		modeBadge: 'Simulated',
		description: 'Simulated template delivery; no external WhatsApp message sent.'
	},
	{
		id: 'sms',
		label: 'SMS',
		modeBadge: 'Simulated',
		description: 'Simulated SMS dispatch via local gateway outbox.'
	},
	{
		id: 'email',
		label: 'Email',
		modeBadge: 'Local Sandbox',
		description: 'Local sandbox capture; never sent to external domains.'
	},
	{
		id: 'web_chat',
		label: 'Web Chat',
		modeBadge: 'Native Local',
		description: 'Native local admissions chat thread.'
	},
	{
		id: 'video',
		label: 'Video Session',
		modeBadge: 'Local Sandbox',
		description: 'Local scheduled link demo for virtual counselling.'
	},
	{
		id: 'walk_in',
		label: 'Walk-in Desk',
		modeBadge: 'Manual Form',
		description: 'Manual campus counselling visit summary.'
	}
];

export interface MaskedLead {
	id: string;
	tenant_id: string;
	team_id: string | null;
	owner_id: string | null;
	display_name: string;
	programme: string;
	source: string;
	stage: LeadStage;
	masked_phone: string | null;
	masked_email: string | null;
	created_at: string;
	updated_at: string;
}

export interface TaskSummary {
	id: string;
	title: string;
	status: string;
	due_at: string;
	is_overdue?: boolean;
	priority?: string;
	assigned_to?: string;
}

export interface LeadDetailResponse {
	lead: MaskedLead;
	open_tasks: TaskSummary[];
	duplicate_review_pending?: boolean;
}

export interface LeadsListResponse {
	items: MaskedLead[];
	limit: number;
	offset: number;
	total_in_scope: number;
}

export interface TimelineInteraction {
	id: string;
	lead_id: string;
	channel: Channel;
	direction: InteractionDirection;
	status: InteractionStatus;
	is_simulated: boolean;
	redacted_summary: string;
	provider_ref: string | null;
	created_at: string;
}

export interface AuditEvent {
	id: string;
	actor_id: string | null;
	resource_type: string;
	resource_id: string | null;
	action: string;
	outcome: 'allow' | 'deny' | 'error';
	timestamp: string;
	event_hash: string;
}

export type RiskDispositionUpdateValue = 'acknowledged' | 'benign' | 'escalated';

export interface RiskEvent {
	id: string;
	session_id: string;
	score: number;
	model_version: string;
	explanation: Record<string, unknown>;
	disposition: 'open' | RiskDispositionUpdateValue;
	created_at: string;
}

export interface HealthPayload {
	status?: string;
	service?: string;
	version?: string;
	database?: string;
	timestamp_utc?: string;
	error?: string;
}

export interface StaffSessionResponse {
	authenticated: true;
	user_id: string;
	tenant_id: string;
	team_id: string | null;
	role: Role;
	expires_at: string;
}

export interface CounsellorSummary {
	id: string;
	display_name: string;
	team_id: string | null;
}

export interface ManagerAnalyticsResponse {
	total_leads: number;
	stage_counts: Array<{ stage: LeadStage; count: number }>;
}

export interface StaffMemberRef {
	id: string;
	display_name: string;
	role: Role;
	team_id: string | null;
	team_name: string;
}

export const MAX_CLIENT_PAGE_LIMIT = 50;
export const DEFAULT_CLIENT_PAGE_LIMIT = 20;

export type SessionStatus =
	| 'unknown'
	| 'authenticated'
	| 'unauthenticated'
	| 'expired'
	| 'revoked'
	| 'denied';

export interface DeviceRecord {
	id: string;
	device_label: string;
	certificate_fingerprint: string;
	status: 'pending' | 'enrolled' | 'revoked';
	enrolled_at: string | null;
}

export type ConsentStatus = 'granted' | 'withdrawn' | 'pending' | 'unknown';
export type ConsentByChannel = Partial<Record<Channel, ConsentStatus>>;

export interface RiskEvaluationSummary {
	model_version: string;
	threshold: number | null;
	precision: number | null;
	recall: number | null;
	false_positive_rate: number | null;
	sample_counts?: Record<string, number>;
	rules_baseline_note?: string;
	is_synthetic_evaluation: boolean;
	rules_fallback?: boolean;
}

export interface SecurityIncidentRecord {
	id: string;
	type: string;
	severity: 'low' | 'medium' | 'high';
	user_id: string;
	device_id: string;
	lead_id: string | null;
	status: 'open' | 'under_review' | 'resolved_demo';
	timestamp: string;
	simulated: boolean;
	manager_review_by: string;
	description: string;
	session_id: string;
	audit_id: string;
}

export interface SessionPreviewRecord {
	id: string;
	user_id: string;
	device_id: string;
	started_at: string;
	ended_at: string | null;
	outcome: 'authorized' | 'denied_unregistered_device' | 'expired';
	ip_masked: string;
	simulated: boolean;
	incident_id: string | null;
}

export interface StageHistoryEntry {
	id: string;
	lead_id: string;
	from_stage: LeadStage | null;
	to_stage: LeadStage;
	changed_by: string;
	timestamp: string;
	reason: string;
}

export interface CourseOption {
	id: string;
	name: string;
	institution_id: string;
	duration_years: number;
	annual_fee_inr_demo: number;
	intake_demo: number;
}

export interface DemoScenarioItem {
	id: string;
	title: string;
	lead_id: string | null;
	user_id: string;
	steps: string[];
	record_refs: string[];
}

export interface PreviewDashboardMetrics {
	reference_date: string;
	total_leads: number;
	new_leads_today: number;
	contacted_leads: number;
	pending_follow_ups: number;
	overdue_follow_ups: number;
	converted: number;
	conversion_rate: number;
	device_compliance: number;
	approved_devices: number;
	total_devices: number;
	security_alerts_open: number;
	avg_response_time_hours: number;
	funnel: Array<{ stage: LeadStage; label: string; count: number }>;
	counsellor_performance: Array<{
		user_id: string;
		name: string;
		assigned: number;
		converted: number;
		pending_tasks: number;
	}>;
}
