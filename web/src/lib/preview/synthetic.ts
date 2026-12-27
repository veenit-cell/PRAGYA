import type {
	AuditEvent,
	MaskedLead,
	RiskEvent,
	Role,
	StaffMemberRef,
	TaskSummary,
	TimelineInteraction
} from '#lib/types.ts';

export const SYNTHETIC_TENANT_ID = '00000000-0000-0000-2026-000000000001';
export const TEAM_NORTH_ID = '00000000-0000-0000-2026-000100000001';
export const TEAM_SOUTH_ID = '00000000-0000-0000-2026-000100000002';

export const SYNTHETIC_STAFF: StaffMemberRef[] = [
	{
		id: '00000000-0000-0000-2026-000200000001',
		display_name: 'Meera Nair (Manager)',
		role: 'manager',
		team_id: null,
		team_name: 'All Teams'
	},
	{
		id: '00000000-0000-0000-2026-000200000002',
		display_name: 'Rohan Verma (North Lead)',
		role: 'team_lead',
		team_id: TEAM_NORTH_ID,
		team_name: 'North Admissions'
	},
	{
		id: '00000000-0000-0000-2026-000200000004',
		display_name: 'Kavya Menon',
		role: 'counsellor',
		team_id: TEAM_NORTH_ID,
		team_name: 'North Admissions'
	},
	{
		id: '00000000-0000-0000-2026-000200000005',
		display_name: 'Devansh Kulkarni',
		role: 'counsellor',
		team_id: TEAM_NORTH_ID,
		team_name: 'North Admissions'
	},
	{
		id: '00000000-0000-0000-2026-000200000006',
		display_name: 'Priya Subramanian',
		role: 'counsellor',
		team_id: TEAM_SOUTH_ID,
		team_name: 'South Admissions'
	}
];

export const SYNTHETIC_LEADS: MaskedLead[] = [
	{
		id: '00000000-0000-0000-2026-000300000001',
		tenant_id: SYNTHETIC_TENANT_ID,
		team_id: TEAM_NORTH_ID,
		owner_id: '00000000-0000-0000-2026-000200000004',
		display_name: 'Aarav Deshmukh',
		programme: 'B.Tech Computer Science',
		source: 'web_form',
		stage: 'new',
		masked_phone: '+91-******0101',
		masked_email: 'a***@example.edu',
		created_at: '2026-12-01T09:00:00Z',
		updated_at: '2026-12-01T09:00:00Z'
	},
	{
		id: '00000000-0000-0000-2026-000300000002',
		tenant_id: SYNTHETIC_TENANT_ID,
		team_id: TEAM_NORTH_ID,
		owner_id: '00000000-0000-0000-2026-000200000004',
		display_name: 'Ishita Chatterjee',
		programme: 'MBA Analytics',
		source: 'campus_fair',
		stage: 'contacted',
		masked_phone: '+91-******0102',
		masked_email: 'i***@example.edu',
		created_at: '2026-12-01T10:00:00Z',
		updated_at: '2026-12-01T11:30:00Z'
	},
	{
		id: '00000000-0000-0000-2026-000300000003',
		tenant_id: SYNTHETIC_TENANT_ID,
		team_id: TEAM_NORTH_ID,
		owner_id: '00000000-0000-0000-2026-000200000004',
		display_name: 'Kabir Malhotra',
		programme: 'B.Des Product Design',
		source: 'referral',
		stage: 'qualified',
		masked_phone: '+91-******0103',
		masked_email: 'k***@example.org',
		created_at: '2026-12-01T11:00:00Z',
		updated_at: '2026-12-01T14:00:00Z'
	},
	{
		id: '00000000-0000-0000-2026-000300000005',
		tenant_id: SYNTHETIC_TENANT_ID,
		team_id: TEAM_NORTH_ID,
		owner_id: '00000000-0000-0000-2026-000200000005',
		display_name: 'Vivaan Joshi',
		programme: 'B.Tech Computer Science',
		source: 'walk_in',
		stage: 'application_started',
		masked_phone: '+91-******0105',
		masked_email: 'v***@example.org',
		created_at: '2026-12-01T13:00:00Z',
		updated_at: '2026-12-01T16:00:00Z'
	},
	{
		id: '00000000-0000-0000-2026-000300000008',
		tenant_id: SYNTHETIC_TENANT_ID,
		team_id: TEAM_SOUTH_ID,
		owner_id: '00000000-0000-0000-2026-000200000006',
		display_name: 'Diya Krishnan',
		programme: 'M.Sc Data Science',
		source: 'web_form',
		stage: 'counselling_scheduled',
		masked_phone: '+91-******0108',
		masked_email: 'd***@example.edu',
		created_at: '2026-12-01T16:00:00Z',
		updated_at: '2026-12-01T17:15:00Z'
	}
];

export const SYNTHETIC_TASKS_BY_LEAD: Record<string, TaskSummary[]> = {
	'00000000-0000-0000-2026-000300000001': [
		{
			id: 'task-01',
			title: 'Initial admissions follow-up (programme brochure)',
			status: 'open',
			due_at: '2026-12-02T09:00:00Z'
		}
	],
	'00000000-0000-0000-2026-000300000002': [
		{
			id: 'task-02',
			title: 'Schedule MBA Analytics counselling slot',
			status: 'open',
			due_at: '2026-12-02T11:00:00Z'
		}
	]
};

export const SYNTHETIC_TIMELINE_SEED: TimelineInteraction[] = [
	{
		id: 'int-01',
		lead_id: '00000000-0000-0000-2026-000300000001',
		channel: 'web_chat',
		direction: 'inbound',
		status: 'received',
		is_simulated: false,
		redacted_summary: 'Asked about B.Tech CSE scholarship eligibility and hostel fee range.',
		provider_ref: 'local-chat-101',
		created_at: '2026-12-01T09:10:00Z'
	},
	{
		id: 'int-02',
		lead_id: '00000000-0000-0000-2026-000300000001',
		channel: 'email',
		direction: 'outbound',
		status: 'simulated_sent',
		is_simulated: true,
		redacted_summary: 'Sent B.Tech Computer Science curriculum overview to masked email.',
		provider_ref: 'sandbox-email-101',
		created_at: '2026-12-01T09:25:00Z'
	},
	{
		id: 'int-03',
		lead_id: '00000000-0000-0000-2026-000300000001',
		channel: 'call',
		direction: 'outbound',
		status: 'simulated_sent',
		is_simulated: true,
		redacted_summary: 'Simulated 4-minute intro call; parent requested weekend video counselling.',
		provider_ref: 'sim-call-101',
		created_at: '2026-12-01T10:05:00Z'
	}
];

export const SYNTHETIC_AUDIT_EVENTS: AuditEvent[] = [
	{
		id: 'aud-01',
		actor_id: '00000000-0000-0000-2026-000200000004',
		resource_type: 'lead',
		resource_id: '00000000-0000-0000-2026-000300000001',
		action: 'lead.view_masked',
		outcome: 'allow',
		timestamp: '2026-12-01T09:05:00Z',
		event_hash: 'sha256:9c8f...preview'
	},
	{
		id: 'aud-02',
		actor_id: '00000000-0000-0000-2026-000200000004',
		resource_type: 'lead',
		resource_id: '00000000-0000-0000-2026-000300000005',
		action: 'lead.view_masked',
		outcome: 'deny',
		timestamp: '2026-12-01T09:12:00Z',
		event_hash: 'sha256:4a12...preview'
	}
];

export const SYNTHETIC_RISK_EVENTS: RiskEvent[] = [
	{
		id: 'risk-01',
		session_id: 'sess-preview-01',
		score: -0.18,
		model_version: 'untrained-preview',
		explanation: {
			record_view_count: 42,
			failed_access: 1,
			denied_export_attempts: 2,
			off_hours_activity: 1,
			new_device_events: 0,
			advisory_note:
				'Preview fixture only — Phase 5 Isolation Forest evaluation will supply measured scores and feature deviations.'
		},
		disposition: 'open',
		created_at: '2026-12-01T10:30:00Z'
	},
	{
		id: 'risk-02',
		session_id: 'sess-preview-02',
		score: -0.09,
		model_version: 'rules-fallback-preview',
		explanation: {
			record_view_count: 19,
			failed_access: 3,
			denied_export_attempts: 0,
			off_hours_activity: 0,
			new_device_events: 1,
			advisory_note:
				'Preview fixture demonstrating rules-only fallback context when ML threshold is unavailable.'
		},
		disposition: 'acknowledged',
		created_at: '2026-12-01T11:15:00Z'
	}
];

export function scopePreviewLeadsForRole(role: Role, extraLeads: MaskedLead[] = []): MaskedLead[] {
	const combined = [...extraLeads, ...SYNTHETIC_LEADS];
	if (role === 'manager') return combined;
	if (role === 'team_lead') {
		return combined.filter((l) => l.team_id === TEAM_NORTH_ID);
	}
	return combined.filter((l) => l.owner_id === '00000000-0000-0000-2026-000200000004');
}

export function formatOwnerLabel(ownerId: string | null): string {
	if (!ownerId) return 'Unassigned';
	const match = SYNTHETIC_STAFF.find((s) => s.id === ownerId);
	return match ? match.display_name : `Owner ${ownerId.slice(0, 8)}…`;
}

export const SYNTHETIC_DEVICES = [
	{
		id: 'dev-01',
		device_label: 'Admissions Desk 01 (North)',
		certificate_fingerprint: 'sha256:4a91...c801',
		status: 'enrolled' as const,
		enrolled_at: '2026-12-01T08:30:00Z'
	},
	{
		id: 'dev-02',
		device_label: 'Admissions Desk 02 (South)',
		certificate_fingerprint: 'sha256:7b12...f410',
		status: 'pending' as const,
		enrolled_at: null
	},
	{
		id: 'dev-03',
		device_label: 'Replaced Terminal (Revoked)',
		certificate_fingerprint: 'sha256:9d04...119a',
		status: 'revoked' as const,
		enrolled_at: '2026-11-15T09:00:00Z'
	}
];

export const SYNTHETIC_CONSENT_BY_LEAD: Record<
	string,
	Partial<Record<'call' | 'whatsapp' | 'sms' | 'email' | 'web_chat' | 'video' | 'walk_in', 'granted' | 'withdrawn' | 'pending'>>
> = {
	'00000000-0000-0000-2026-000300000001': {
		call: 'granted',
		whatsapp: 'granted',
		sms: 'pending',
		email: 'granted',
		web_chat: 'granted',
		video: 'granted',
		walk_in: 'granted'
	},
	'00000000-0000-0000-2026-000300000002': {
		call: 'granted',
		whatsapp: 'withdrawn',
		sms: 'withdrawn',
		email: 'granted',
		web_chat: 'granted',
		video: 'pending',
		walk_in: 'granted'
	}
};
