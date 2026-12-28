import { expect, test } from '@playwright/test';

const leadId = '00000000-0000-4000-8000-000000000111';
const lead = {
  id: leadId, tenant_id: '00000000-0000-4000-8000-000000000001', team_id: '00000000-0000-4000-8000-000000000002',
  owner_id: '00000000-0000-4000-8000-000000000003', display_name: 'Synthetic Masked Lead',
  programme: 'B.Tech', source: 'web_form', stage: 'contacted', masked_phone: '+91-******0199',
  masked_email: 's***@example.invalid', created_at: '2026-12-28T00:00:00Z', updated_at: '2026-12-28T00:00:00Z'
};
const counts = ['new','contacted','qualified','counselling_scheduled','application_started','enrolled','closed_lost'].map((stage) => ({stage, count: stage === 'contacted' ? 1 : 0}));

async function installStub(page: import('@playwright/test').Page, role: 'counsellor' | 'manager') {
  await page.route('**/api/**', async (route) => {
    const path = new URL(route.request().url()).pathname;
    const json = (body: unknown, status = 200) => route.fulfill({status, contentType:'application/json', body: JSON.stringify(body)});
    if (path === '/api/auth/me') return json({authenticated:true, role, user_id: lead.owner_id, tenant_id: lead.tenant_id, team_id: lead.team_id, expires_at:'2026-12-29T00:00:00Z'});
    if (path === '/api/leads') return json({items:[lead], total_in_scope:1, limit:50, offset:0});
    if (path === `/api/leads/${leadId}`) return json({lead, open_tasks:[], duplicate_review_pending:false});
    if (path === `/api/leads/${leadId}/timeline`) return json({items:[]});
    if (path === '/api/counsellors') return json({items:[]});
    if (path === '/api/manager/analytics') return json({total_leads:1, stage_counts:counts});
    if (path === '/api/manager/risk') return json({items:[]});
    if (path === '/api/manager/audit') return json({items:[]});
    if (path === '/api/health' || path === '/api/ready') return json({status:'ok', database:'connected'});
    return json({error:'not_found',message:'Not implemented in fixture'},404);
  });
}

test('counsellor modules have distinct URLs and live-data states without preview', async ({page}) => {
  await installStub(page,'counsellor');
  for (const [route, heading] of [
    ['/dashboard','Dashboard'], ['/leads','Leads'], ['/pipeline','Admissions pipeline'],
    ['/tasks','Follow-up tasks'], ['/communications','Communications']
  ]) {
    await page.goto(route);
    await expect(page.getByRole('heading',{level:1,name:heading})).toBeVisible();
    await expect(page.getByText('UI Preview: Off')).toHaveCount(0);
    await expect(page.getByText('Client-Only Synthetic Preview Active:')).toHaveCount(0);
  }
  await page.goto('/leads');
  await page.getByRole('button',{name:/Synthetic Masked Lead/}).click();
  await expect(page).toHaveURL(new RegExp(`/leads/${leadId}$`));
  await expect(page.getByRole('heading',{level:1,name:'Lead details'})).toBeVisible();
  await expect(page.getByText('+91-******0199').first()).toBeVisible();
});

test('manager analytics, risk and audit are separate authorized modules', async ({page}) => {
  await installStub(page,'manager');
  for (const [route, heading] of [
    ['/analytics','Institutional analytics'], ['/risk','Advisory session risk'], ['/audit','Audit activity'], ['/settings','Settings & access']
  ]) {
    await page.goto(route);
    await expect(page.getByRole('heading',{level:1,name:heading})).toBeVisible();
    await expect(page.getByText('UI Preview: Off')).toHaveCount(0);
  }
  await page.goto('/analytics');
  await expect(page.getByRole('heading',{name:'Aggregate Admissions Funnel'})).toBeVisible();
  await expect(page.getByRole('heading',{name:'Advisory Session Risk Review'})).toHaveCount(0);
  await page.goto('/risk');
  await expect(page.getByRole('heading',{name:'Advisory Session Risk Review'})).toBeVisible();
  await expect(page.getByRole('heading',{name:/Record-Level Audit Ledger/})).toHaveCount(0);
  await page.goto('/audit');
  await expect(page.getByRole('heading',{name:/Record-Level Audit Ledger/})).toBeVisible();
});
