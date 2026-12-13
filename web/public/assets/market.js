// Keep the session cookie scoped to /admin, with bookmarkable report URLs.
if (/^\/admin\/(piyasa|favoriler(?:\/\d+)?)$/.test(location.pathname)) {
  history.replaceState(null, '', location.pathname.slice(6) + location.search);
}
const search = document.querySelector('#area');
const kind = document.querySelector('#kind');
if (search && kind) {
  function filter() {
    let n = 0;
    for (const row of document.querySelectorAll('tbody tr')) {
      row.hidden = !row.cells[0].textContent.toLocaleLowerCase('tr').includes(search.value.trim().toLocaleLowerCase('tr'))
        || !!kind.value && row.cells[1].textContent !== kind.value;
      if (!row.hidden) n++;
    }
    document.querySelector('output').textContent = n + ' sonuç';
  }
  search.oninput = kind.onchange = filter;
  filter();
}
