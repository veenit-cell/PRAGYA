import {
	PIPELINE_STAGES,
	type DeviceRecord,
	type LeadStage,
	type MaskedLead,
	type PreviewDashboardMetrics,
	type SecurityIncidentRecord,
	type StaffMemberRef,
	type TaskSummary,
	type TimelineInteraction
} from '#lib/types.ts';

function toIstDateKey(isoTimestamp: string): string {
	const ms = Date.parse(isoTimestamp);
	if (Number.isNaN(ms)) return '';
	// Reference day check in IST (+05:30) matching demo_master.json reporting_period
	const ist = new Date(ms + 330 * 60 * 1000);
	return ist.toISOString().slice(0, 10);
}

export function isTaskOverdue(task: TaskSummary, referenceIso: string): boolean {
	if (task.status === 'completed' || task.status === 'cancelled') return false;
	if (task.is_overdue === true) return true;
	const dueMs = Date.parse(task.due_at);
	const refMs = Date.parse(referenceIso);
	return !Number.isNaN(dueMs) && !Number.isNaN(refMs) && dueMs < refMs;
}

/**
 * Computes CRM & security dashboard metrics strictly from live preview records using
 * the documented formulas in `demo_master.json` (`dashboard_metrics.formulas`), so UI KPIs
 * never drift from filtered or mutated preview records.
 */
export function computePreviewDashboardMetrics(input: {
	referenceDate: string;
	leads: MaskedLead[];
	tasksByLead: Record<string, TaskSummary[]>;
	communications: TimelineInteraction[];
	devices: DeviceRecord[];
	incidents: SecurityIncidentRecord[];
	staff: StaffMemberRef[];
}): PreviewDashboardMetrics {
	const { referenceDate, leads, tasksByLead, communications, devices, incidents, staff } = input;
	const refDayIst = toIstDateKey(referenceDate);

	const total_leads = leads.length;
	const new_leads_today = leads.filter((l) => toIstDateKey(l.created_at) === refDayIst).length;
	const contacted_leads = leads.filter((l) => l.stage !== 'new').length;
	const converted = leads.filter((l) => l.stage === 'enrolled').length;
	const conversion_rate = total_leads > 0 ? Number((converted / total_leads).toFixed(4)) : 0;

	const allTasks = Object.values(tasksByLead).flat();
	let pending_follow_ups = 0;
	let overdue_follow_ups = 0;
	for (const t of allTasks) {
		if (t.status === 'completed' || t.status === 'cancelled') continue;
		if (isTaskOverdue(t, referenceDate)) {
			overdue_follow_ups += 1;
		} else {
			pending_follow_ups += 1;
		}
	}

	const approved_devices = devices.filter((d) => d.status === 'enrolled').length;
	const total_devices = devices.length;
	const device_compliance =
		total_devices > 0 ? Number((approved_devices / total_devices).toFixed(4)) : 0;

	const security_alerts_open = incidents.filter((i) => i.status !== 'resolved_demo').length;

	const firstCommMsByLead = new Map<string, number>();
	for (const comm of communications) {
		const ms = Date.parse(comm.created_at);
		if (Number.isNaN(ms)) continue;
		const existing = firstCommMsByLead.get(comm.lead_id);
		if (existing === undefined || ms < existing) {
			firstCommMsByLead.set(comm.lead_id, ms);
		}
	}

	const responseHours: number[] = [];
	for (const lead of leads) {
		const firstComm = firstCommMsByLead.get(lead.id);
		const createdMs = Date.parse(lead.created_at);
		if (firstComm !== undefined && !Number.isNaN(createdMs)) {
			responseHours.push((firstComm - createdMs) / 3_600_000);
		}
	}
	const avg_response_time_hours =
		responseHours.length > 0
			? Number((responseHours.reduce((a, b) => a + b, 0) / responseHours.length).toFixed(2))
			: 0;

	const stageMap = new Map<LeadStage, number>();
	for (const s of PIPELINE_STAGES) stageMap.set(s.id, 0);
	for (const l of leads) {
		stageMap.set(l.stage, (stageMap.get(l.stage) ?? 0) + 1);
	}
	const funnel = PIPELINE_STAGES.map((s) => ({
		stage: s.id,
		label: s.label,
		count: stageMap.get(s.id) ?? 0
	}));

	const taskCountByOwner = new Map<string, number>();
	for (const [leadId, tasks] of Object.entries(tasksByLead)) {
		const fallbackOwner = leads.find((l) => l.id === leadId)?.owner_id ?? null;
		for (const t of tasks) {
			if (t.status === 'completed' || t.status === 'cancelled') continue;
			const owner = t.assigned_to ?? fallbackOwner;
			if (owner) taskCountByOwner.set(owner, (taskCountByOwner.get(owner) ?? 0) + 1);
		}
	}

	const counsellors = staff.filter((s) => s.role === 'counsellor');
	const counsellor_performance = counsellors
		.map((c) => {
			const owned = leads.filter((l) => l.owner_id === c.id);
			return {
				user_id: c.id,
				name: c.display_name,
				assigned: owned.length,
				converted: owned.filter((l) => l.stage === 'enrolled').length,
				pending_tasks: taskCountByOwner.get(c.id) ?? 0
			};
		})
		.filter((row) => row.assigned > 0 || row.pending_tasks > 0);

	return {
		reference_date: referenceDate,
		total_leads,
		new_leads_today,
		contacted_leads,
		pending_follow_ups,
		overdue_follow_ups,
		converted,
		conversion_rate,
		device_compliance,
		approved_devices,
		total_devices,
		security_alerts_open,
		avg_response_time_hours,
		funnel,
		counsellor_performance
	};
}
