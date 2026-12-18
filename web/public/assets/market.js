export const fold=value=>String(value).toLocaleLowerCase('tr-TR').normalize('NFD').replace(/[\u0300-\u036f]/g,'').replace(/ı/g,'i');
export function matches(text,query){return fold(query).trim().split(/\s+/).filter(Boolean).every(word=>fold(text).includes(word));}
if(typeof document!=='undefined'){
  // The session cookie remains restricted to /admin, including private CRM.
  if(/^\/admin\/(piyasa|favoriler(?:\/\d+)?)$/.test(location.pathname))history.replaceState(null,'',location.pathname.slice(6)+location.search);
  const search=document.querySelector('#area'),kind=document.querySelector('#kind'),district=document.querySelector('#district');
  if(search&&kind&&district){
    function filter(){
      let count=0;
      for(const row of document.querySelectorAll('[data-record]')){
        row.hidden=!matches(row.textContent,search.value)||Boolean(kind.value&&row.dataset.kind!==kind.value)||Boolean(district.value&&row.dataset.district!==district.value);
        if(!row.hidden)count++;
      }
      for(const group of document.querySelectorAll('[data-group]'))group.hidden=![...group.querySelectorAll('[data-record]')].some(row=>!row.hidden);
      for(const region of document.querySelectorAll('[data-region]'))region.hidden=![...region.querySelectorAll('[data-group]')].some(group=>!group.hidden);
      document.querySelector('output').textContent=count+' sonuç';
    }
    search.oninput=kind.onchange=district.onchange=filter;filter();
  }
}
