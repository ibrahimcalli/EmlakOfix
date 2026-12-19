import test from 'node:test';
import assert from 'node:assert/strict';
import {makeEnv} from './shim.js';
import {ensureSeed} from '../src/seed.js';
import {call} from '../src/testkit.js';

test('Ayrı portföy okuma anahtarı yalnız portföy okuyabilir',async()=>{
 const env=makeEnv();await ensureSeed(env);
 env.PORTFOLIO_READ_TOKEN='b'.repeat(64);env.SITE_TOKEN='a'.repeat(64);
 const path='/api/recovery/listings';
 assert.equal((await call(env,path)).status,401);
 const request=(p,method='GET',token=env.PORTFOLIO_READ_TOKEN)=>call(env,p,{method,headers:{authorization:'Bearer '+token}});
 const page=await request(path);assert.equal(page.status,200);assert.equal(page.headers.get('cache-control'),'no-store');
 const data=await page.json();assert.ok(Array.isArray(data.listings));assert.equal(data.settings,undefined);assert.equal(data.users,undefined);
 assert.equal((await request(path,'POST')).status,405);
 assert.equal((await request('/api/sync/export')).status,401);
 assert.equal((await request('/api/sync/listing/1','DELETE')).status,401);
 assert.equal((await request(path,'GET','c'.repeat(64))).status,401);
});
