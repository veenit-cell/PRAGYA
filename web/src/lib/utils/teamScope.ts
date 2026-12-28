/** Returns only active counsellors belonging to the lead's exact team; never falls back cross-team. */
export function eligibleTeamCounsellors<T extends { role: string; team_id: string | null }>(
	staff: readonly T[],
	teamId: string | null | undefined
): T[] {
	if (!teamId) return [];
	return staff.filter((member) => member.role === 'counsellor' && member.team_id === teamId);
}
