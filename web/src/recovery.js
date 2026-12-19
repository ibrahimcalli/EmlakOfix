// Dedicated desktop recovery key: listing reads only, never settings or writes.
import {safeEqual} from './crypto.js';
import {all} from './env.js';
import {jsonResponse} from './util.js';
export async function recoveryListings(request,env){
  if(request.method!=='GET')return jsonResponse({ok:false,error:'Yalnız okuma desteklenir.'},405,{allow:'GET'});
  const configured=String(env.PORTFOLIO_READ_TOKEN||'');
  const token=/^Bearer ([a-f0-9]{64})$/.exec(request.headers.get('authorization')||'')?.[1]||'';
  if(!/^[a-f0-9]{64}$/.test(configured)||!token||!await safeEqual(configured,token))return jsonResponse({ok:false,error:'Portföy okuma anahtarı geçersiz.'},401);
  return jsonResponse({ok:true,version:1,exported_at:new Date().toISOString(),listings:await all(env,'SELECT * FROM listings ORDER BY id')});
}
