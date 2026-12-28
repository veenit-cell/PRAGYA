import base64,json,os,pathlib,secrets,socket,subprocess,tempfile,time,urllib.error,urllib.request
repo=pathlib.Path.cwd()
root=repo/'.local'
pg=root/'postgresql-16.16-4/pgsql/bin'
exe=root/'target/debug/pragya-api.exe'
test=pathlib.Path(tempfile.mkdtemp(prefix='phase2-pg-',dir=root))
data=test/'data'
def port():
    with socket.socket() as s:
        s.bind(('127.0.0.1',0))
        return s.getsockname()[1]
dp,ap=port(),port()
env={k:v for k,v in os.environ.items() if not k.startswith('PG')}
env.update(PATH=str(pg)+os.pathsep+str(root/'w64devkit-2.12.1/w64devkit/bin')+os.pathsep+env['PATH'],PGHOST='127.0.0.1',PGPORT=str(dp),PGCONNECT_TIMEOUT='4')
owner,crm,vault,audit=('pragya_migrator','pragya_crm_test','pragya_vault_test','pragya_audit_test')
pw={r:secrets.token_hex(24) for r in (owner,crm,vault,audit)}
keys={k:base64.b64encode(secrets.token_bytes(32)).decode() for k in ('VAULT_AEAD_KEY_V1','VAULT_HMAC_KEY_V1')}
flags=subprocess.CREATE_NO_WINDOW
def run(label,args,e=env,stdin=None,expected=0):
    res=subprocess.run([str(x) for x in args],cwd=test,env=e,input=stdin,text=True,capture_output=True,timeout=45,creationflags=flags)
    if res.returncode!=expected:
        msg=res.stderr or res.stdout
        for secret in (*pw.values(),*keys.values()): msg=msg.replace(secret,'[hidden]')
        raise RuntimeError(f'{label}: exit {res.returncode}: {msg[-1200:]}')
    return res.stdout.strip(),res.stderr.strip()
def sql(r,s,db='pragya_crm'):
    return run('psql '+r,[pg/'psql.exe','-XAtqw','-v','ON_ERROR_STOP=1','-U',r,'-d',db],dict(env,PGPASSWORD=pw[r]),s)[0]
def url(r): return f'postgres://{r}:{pw[r]}@127.0.0.1:{dp}/pragya_crm'
def expect(actual,want):
    if actual!=want: raise RuntimeError(f'Expected {want!r}, got {actual!r}')
app=server=None
try:
    with tempfile.TemporaryDirectory(dir=test) as a:
        f=pathlib.Path(a)/'pw'; f.write_text(pw[owner]+'\n',encoding='ascii')
        run('initdb',[pg/'initdb.exe','-D',data,'-U',owner,'-A','scram-sha-256','--pwfile',f,'--locale=C','--encoding=UTF8','--no-instructions'])
    with (test/'postgres.log').open('w') as log:
        server=subprocess.Popen([pg/'postgres.exe','-D',data,'-h','127.0.0.1','-p',str(dp)],cwd=test,env=env,stdin=subprocess.DEVNULL,stdout=log,stderr=log,creationflags=flags)
    for _ in range(45):
        if server.poll() is not None: raise RuntimeError(f'Postgres exited {server.returncode}')
        result=subprocess.run([pg/'pg_isready.exe','-q','-U',owner,'-d','postgres'],cwd=test,env=env,timeout=5,creationflags=flags)
        if result.returncode==0: break
        time.sleep(.25)
    else: raise RuntimeError('Postgres did not become ready')
    sql(owner,'CREATE DATABASE pragya_crm;','postgres')
    boot=dict(env,PGPASSWORD=pw[owner],POSTGRES_USER=owner,POSTGRES_DB='pragya_crm')
    for k,r in [('CRM',crm),('VAULT',vault),('AUDIT',audit)]:
        boot.update({f'POSTGRES_{k}_USER':r,f'POSTGRES_{k}_PASSWORD':pw[r]})
    run('role bootstrap',[r'D:/Git/bin/bash.exe','--noprofile','--norc','-s'],boot,(repo/'infra/postgres/init/01-roles.sh').read_text())
    mig=dict(env,MIGRATION_DATABASE_URL=url(owner),MIGRATIONS_DIR=str(repo/'migrations'))
    for _ in range(2): run('SQLx migrate',[exe,'--migrate'],mig)
    expect(sql(owner,"SELECT rolcanlogin FROM pg_roles WHERE rolname IN ('pragya_crm','pragya_vault','pragya_audit') ORDER BY rolname;"),'f\nf\nf')
    expect(sql(crm,"SELECT pg_has_role(current_user,'pragya_crm','USAGE'),pg_has_role(current_user,'pragya_vault','USAGE'),pg_has_role(current_user,'pragya_audit','USAGE');"),'t|f|f')
    expect(sql(vault,"SELECT has_table_privilege(current_user,'student_pii','SELECT');"),'t')
    expect(sql(audit,"SELECT has_table_privilege(current_user,'audit_events','UPDATE');"),'f')
    print('PASS custom login roles inherit only their designated fixed privilege role',flush=True)
    expect(sql(owner,'SELECT count(*) FROM _sqlx_migrations WHERE success;'),'6')
    seedenv=dict(env,**keys,SEED_DATABASE_URL=url(owner),DATABASE_URL='')
    _,err=run('seed without dedicated URL',[exe,'--seed'],dict(seedenv,DATABASE_URL=url(crm),SEED_DATABASE_URL=''),expected=1)
    assert 'requires SEED_DATABASE_URL' in err
    for _ in range(2): run('synthetic seed',[exe,'--seed'],seedenv)
    counts='SELECT (SELECT count(*) FROM leads),(SELECT count(*) FROM consent),(SELECT count(*) FROM student_pii),(SELECT count(*) FROM tasks);'
    initial=sql(owner,counts)
    expect(initial,'12|12|12|12')
    print('PASS six migrations replayed; seed twice leaves 12 leads, contacts, consent rows and tasks',flush=True)
    expect(sql(crm,"SELECT has_table_privilege(current_user,'student_pii','SELECT'),has_table_privilege(current_user,'student_pii','INSERT');"),'f|f')
    guard="SELECT has_function_privilege(current_user,'public.store_intake_contact(uuid,uuid,bytea,bytea,text,bytea,bytea,text,jsonb,integer,timestamptz)','EXECUTE');"
    expect(sql(crm,guard),'t')
    expect(sql(audit,guard),'f')
    e=dict(env,**keys,APP_HOST='127.0.0.1',APP_PORT=str(ap),DATABASE_URL=url(crm),VAULT_DATABASE_URL=url(vault),PRAGYA_DEV_CONTEXT='true')
    with (test/'api.log').open('w') as log:
        app=subprocess.Popen([exe],cwd=test,env=e,stdin=subprocess.DEVNULL,stdout=log,stderr=log,creationflags=flags)
    op=urllib.request.build_opener(urllib.request.ProxyHandler({}))
    def http(path,method='GET',payload=None,headers=None):
        h={'Content-Type':'application/json',**(headers or {})}
        req=urllib.request.Request(f'http://127.0.0.1:{ap}{path}',data=json.dumps(payload).encode() if payload is not None else None,method=method,headers=h)
        try:
            with op.open(req,timeout=5) as r:return r.status,(None if r.status==204 else json.load(r))
        except urllib.error.HTTPError as x:return x.code,json.load(x)
    for _ in range(30):
        if app.poll() is not None: raise RuntimeError(f'API exited {app.returncode}')
        try: expect(http('/ready')[0],200); break
        except urllib.error.URLError: time.sleep(.25)
    else: raise RuntimeError('API did not listen')
    raw='phase2.synthetic@example.org'
    payload={'display_name':'Synthetic Transaction Probe','programme':'Sample','source':'test','email':raw,'consent_channels':['email']}
    expect(http('/intake','POST',dict(payload,email=''))[0],400)
    expect(http('/intake','POST',dict(payload,email='a@@example.org'))[0],400)
    expect(http('/intake','POST',dict(payload,email='',phone='call-me-1234567890'))[0],400)
    expect(sql(owner,counts),initial)
    sql(owner,'ALTER TABLE student_pii ADD CONSTRAINT phase2_test_reject_contact CHECK (false) NOT VALID;')
    expect(http('/intake','POST',payload)[0],503)
    expect(sql(owner,counts),initial)
    sql(owner,'ALTER TABLE student_pii DROP CONSTRAINT phase2_test_reject_contact;')
    code,lead=http('/intake','POST',payload)
    expect(code,201)
    assert lead['owner_id'] and lead['masked_email'] and raw not in json.dumps(lead)
    expect(sql(owner,counts),'13|13|13|12')
    expect(sql(owner,"SELECT (encrypted_email IS NOT NULL AND email_nonce IS NOT NULL AND masked_email IS NOT NULL) FROM student_pii WHERE lead_id='"+lead['id']+"';"),'t')
    print('PASS invalid intake leaves state unchanged; forced vault write failure rolls back lead and consent; retry commits a masked, allocated lead',flush=True)
    headers={'x-pragya-dev-tenant':lead['tenant_id'],'x-pragya-dev-user':'20260002-0000-0000-0000-000000000001','x-pragya-dev-role':'manager'}
    manager_id=headers['x-pragya-dev-user']
    expect(http('/leads/'+lead['id']+'/assign','POST',{'owner_id':manager_id},headers)[0],400)
    expect(sql(owner,"SELECT owner_id FROM leads WHERE id='"+lead['id']+"';"),lead['owner_id'])
    code,detail=http('/leads/'+lead['id'],headers=headers)
    expect(code,200)
    expect(detail['lead']['masked_email'],lead['masked_email'])
    expect(http('/leads/'+lead['id']+'/stage','PATCH',{'stage':'contacted'},headers)[0],200)
    persisted_stage="SELECT stage FROM leads WHERE id='"+lead['id']+"';"
    expect(sql(owner,persisted_stage),'contacted')
    expect(http('/leads/'+lead['id']+'/stage','PATCH',{'stage':'enrolled'},headers)[0],422)
    expect(sql(owner,persisted_stage),'contacted')
    expect(http('/leads?limit=51',headers=headers)[0],400)
    expect(http('/leads/'+lead['id'],headers=dict(headers,**{'x-pragya-dev-tenant':'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'}))[0],404)
    expect(http('/leads')[0],401)
    print('PASS database-backed masked detail, stage transition, list bound and tenant scope',flush=True)
    expect(detail['duplicate_review_pending'],False)
    duplicate_payload=dict(payload,display_name='Synthetic Duplicate Probe',email=raw.upper())
    code,duplicate=http('/intake','POST',duplicate_payload)
    expect(code,201)
    assert 'duplicate_review_pending' not in duplicate and raw not in json.dumps(duplicate).lower()
    expect(duplicate['id'] == lead['id'],False)
    code,dup_detail=http('/leads/'+duplicate['id'],headers=headers)
    expect(code,200)
    expect(dup_detail['duplicate_review_pending'],True)
    counsellor=dict(headers,**{'x-pragya-dev-role':'counsellor','x-pragya-dev-user':duplicate['owner_id']})
    code,counsellor_detail=http('/leads/'+duplicate['id'],headers=counsellor)
    expect(code,200)
    assert 'duplicate_review_pending' not in counsellor_detail
    path='/leads/'+duplicate['id']+'/duplicate-review'
    expect(http(path,'POST',headers=counsellor)[0],403)
    expect(http(path,'POST')[0],401)
    expect(http(path,'POST',headers=dict(headers,**{'x-pragya-dev-tenant':'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'}))[0],404)
    expect(http(path,'POST',headers=headers)[0],204)
    expect(http(path,'POST',headers=headers)[0],204)
    expect(http('/leads/'+duplicate['id'],headers=headers)[1]['duplicate_review_pending'],False)
    expect(sql(owner,counts),'14|14|14|12')
    guard2="SELECT has_function_privilege(current_user,'public.intake_contact_matches(uuid,text[])','EXECUTE');"
    expect(sql(crm,guard2),'t')
    expect(sql(audit,guard2),'f')
    print('PASS same-tenant token duplicate, masked public response, manager-only flag and idempotent clearance; cross-tenant and non-manager denied',flush=True)
    from concurrent.futures import ThreadPoolExecutor
    concurrent_payload=dict(payload,display_name='Synthetic Concurrent Probe',email='phase2.concurrent@example.org')
    with ThreadPoolExecutor(max_workers=2) as workers:
        concurrent=list(workers.map(lambda _: http('/intake','POST',concurrent_payload),range(2)))
    assert all(code==201 for code,_ in concurrent)
    review_flags=[]
    for _,item in concurrent:
        code,record=http('/leads/'+item['id'],headers=headers)
        expect(code,200)
        review_flags.append(record['duplicate_review_pending'])
    expect(sorted(review_flags),[False,True])
    expect(sql(owner,counts),'16|16|16|12')
    print('PASS concurrent same-tenant intake serializes duplicate decisions',flush=True)
    from datetime import datetime,timezone,timedelta
    due=(datetime.now(timezone.utc)+timedelta(days=1)).isoformat()
    tasks_path='/leads/'+lead['id']+'/tasks'
    expect(http(tasks_path,'POST',{'title':' ','due_at':due},headers)[0],400)
    past=(datetime.now(timezone.utc)-timedelta(days=1)).isoformat()
    expect(http(tasks_path,'POST',{'title':'Too late','due_at':past},headers)[0],400)
    expect(http(tasks_path,'POST',{'title':'Synthetic follow-up','due_at':due})[0],401)
    expect(http(tasks_path,'POST',{'title':'Synthetic follow-up','due_at':due},dict(headers,**{'x-pragya-dev-tenant':'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'}))[0],404)
    other='20260002-0000-0000-0000-000000000004' if lead['owner_id']!='20260002-0000-0000-0000-000000000004' else '20260002-0000-0000-0000-000000000005'
    other_actor=dict(headers,**{'x-pragya-dev-role':'counsellor','x-pragya-dev-user':other})
    expect(http(tasks_path,'POST',{'title':'Synthetic follow-up','due_at':due},other_actor)[0],403)
    code,task=http(tasks_path,'POST',{'title':' Synthetic follow-up ','due_at':due},headers)
    expect(code,201)
    expect(task['title'],'Synthetic follow-up')
    expect(task['status'],'open')
    assert any(t['id']==task['id'] for t in http('/leads/'+lead['id'],headers=headers)[1]['open_tasks'])
    old_actor=dict(headers,**{'x-pragya-dev-role':'counsellor','x-pragya-dev-user':lead['owner_id']})
    complete_path=tasks_path+'/'+task['id']+'/complete'
    expect(http(complete_path,'POST',headers=other_actor)[0],403)
    expect(http(complete_path,'POST',headers=old_actor)[0],204)
    expect(http(complete_path,'POST',headers=old_actor)[0],204)
    assert not any(t['id']==task['id'] for t in http('/leads/'+lead['id'],headers=headers)[1]['open_tasks'])
    code,transfer_task=http(tasks_path,'POST',{'title':'Transfer on reassignment','due_at':due},headers)
    expect(code,201)
    expect(http('/leads/'+lead['id']+'/assign','POST',{'owner_id':other},headers)[0],200)
    expect(http(tasks_path+'/'+transfer_task['id']+'/complete','POST',headers=old_actor)[0],403)
    expect(http(tasks_path+'/'+transfer_task['id']+'/complete','POST',headers=other_actor)[0],204)
    q="BEGIN; SET LOCAL app.current_tenant_id = '"+lead['tenant_id']+"'; SELECT owner_id::text || '|' || status || '|' || (completed_at IS NOT NULL)::text FROM tasks WHERE id = '"+transfer_task['id']+"'; COMMIT;"
    expect(sql(crm,q),other+'|completed|true')
    print('PASS future task validation, role and tenant scope, open detail, idempotent completion and task owner transfer',flush=True)
    code,cancelled=http(tasks_path,'POST',{'title':'Cancelled synthetic task','due_at':due},headers)
    expect(code,201)
    cancel_sql="BEGIN; SET LOCAL app.current_tenant_id = '"+lead['tenant_id']+"'; UPDATE tasks SET status = 'cancelled' WHERE id = '"+cancelled['id']+"'; COMMIT;"
    sql(crm,cancel_sql)
    expect(http(tasks_path+'/'+cancelled['id']+'/complete','POST',headers=headers)[0],422)
    expect(http('/leads/'+duplicate['id']+'/tasks/'+task['id']+'/complete','POST',headers=headers)[0],404)
    assert not any(t['id']==cancelled['id'] for t in http('/leads/'+lead['id'],headers=headers)[1]['open_tasks'])
    print('PASS cancelled follow-up rejects completion and task IDs stay scoped to their lead',flush=True)
    tenant_b='bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb'
    team_b='cccccccc-cccc-4ccc-8ccc-cccccccccccc'
    manager_b='dddddddd-dddd-4ddd-8ddd-dddddddddddd'
    counsellor_b='eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee'
    sql(owner,f"""
BEGIN;
SET LOCAL app.current_tenant_id = '{tenant_b}';
INSERT INTO tenants(id,slug,name) VALUES ('{tenant_b}','phase2-secondary','Synthetic Secondary Institution');
INSERT INTO teams(id,tenant_id,name) VALUES ('{team_b}','{tenant_b}','Synthetic Secondary Team');
INSERT INTO users(id,tenant_id,team_id,email,display_name,role,password_hash)
VALUES ('{manager_b}','{tenant_b}',NULL,'manager@secondary.invalid','Synthetic Secondary Manager','manager','disabled'),
       ('{counsellor_b}','{tenant_b}','{team_b}','counsellor@secondary.invalid','Synthetic Secondary Counsellor','counsellor','disabled');
COMMIT;
""")
    code,second=http('/intake','POST',dict(payload,tenant_slug='phase2-secondary',email='second@example.invalid'))
    expect(code,201)
    expect(second['tenant_id'],tenant_b)
    expect(second['owner_id'],counsellor_b)
    headers_b={'x-pragya-dev-tenant':tenant_b,'x-pragya-dev-user':manager_b,'x-pragya-dev-role':'manager'}
    expect(http('/leads/'+second['id'],headers=headers)[0],404)
    expect(http('/leads/'+lead['id'],headers=headers_b)[0],404)
    expect(http('/leads/'+second['id']+'/stage','PATCH',{'stage':'contacted'},headers)[0],404)
    expect(http('/leads/'+second['id']+'/tasks','POST',{'title':'Cross-tenant denied','due_at':due},headers)[0],404)
    expect(http('/leads/'+second['id']+'/assign','POST',{'owner_id':other},headers_b)[0],400)
    expect(sql(owner,"SELECT owner_id FROM leads WHERE id='"+second['id']+"';"),counsellor_b)
    expect(http('/leads',headers=headers_b)[1]['total_in_scope'],1)
    expect(http('/leads/'+second['id']+'/stage','PATCH',{'stage':'contacted'},headers_b)[0],200)
    print('PASS two populated synthetic tenants isolate list, detail, stage, task and assignment operations',flush=True)
finally:
    if app and app.poll() is None: app.terminate(); app.wait(timeout=10)
    if server and server.poll() is None:
        run('pg_ctl stop',[pg/'pg_ctl.exe','-D',data,'-m','fast','-w','-t','20','stop'])
        server.wait(timeout=8)
    print('Temporary services stopped. Artifacts: '+str(test.relative_to(repo)),flush=True)
