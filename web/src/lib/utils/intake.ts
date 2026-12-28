export function maskPhonePreview(raw: string): string {
	const digits = raw.replace(/\D/g, '');
	const tail = digits.slice(-4) || '0000';
	return `******${tail}`;
}

export function maskEmailPreview(raw: string): string {
	const [local, domain] = raw.trim().toLowerCase().split('@');
	if (!local || !domain) return '***';
	return `${local[0]}***@${domain}`;
}

export function validateIntakeFields(
	nameTrim: string,
	progTrim: string,
	phoneTrim: string,
	emailTrim: string
): string | null {
	if (!nameTrim || nameTrim.length > 120) {
		return 'Applicant display name must be 1 to 120 characters.';
	}
	if (!progTrim || progTrim.length > 120) {
		return 'Programme must be 1 to 120 characters.';
	}
	if (!phoneTrim && !emailTrim) {
		return 'Provide at least one synthetic contact identifier (phone or email).';
	}
	if (phoneTrim) {
		const digits = phoneTrim.replace(/\D/g, '');
		if (digits.length < 7 || digits.length > 15) {
			return 'Phone must contain between 7 and 15 digits.';
		}
	}
	if (emailTrim) {
		const parts = emailTrim.split('@');
		const valid =
			emailTrim.length <= 254 &&
			parts.length === 2 &&
			parts[0].length > 0 &&
			parts[1].includes('.');
		if (!valid) {
			return 'Email must be a valid email address.';
		}
	}
	return null;
}
