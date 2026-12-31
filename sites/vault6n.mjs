// TRIA Vault 6N Sites 0.3.0 — pure ranking kernel, no storage or network.
const edges = [[1,3,2,4],[0,5,2,4],[0,5,1,3],[0,5,2,4],[0,5,1,3],[1,3,2,4]];
// N6 coefficients E,D,M,C = 0,0,0,1.
const merge = (a,b) => Math.sign(a+b);
export function net(raw) {
  if (!Array.isArray(raw) || raw.length !== 6 ||
      !Array.from(raw).every(x => x === 0 || x === 1 || x === -1))
    throw new TypeError('Expected six ternary values');
  let state = raw;
  for(let k=0;k<2;k++) {
    state = edges.map(([a,b,c,d],i) =>
      merge(raw[i],merge(merge(state[a],state[b]),merge(state[c],state[d]))));
  }
  return state;
}
function dateOK(v) {
  return typeof v === 'string' && /^[0-9]{4}-[0-9]{2}-[0-9]{2}$/.test(v) &&
    !v.startsWith('0000') && Number.isFinite(Date.parse(v)) &&
    new Date(v).toISOString().slice(0,10) === v;
}
const fold = x => x.normalize('NFKC').toLowerCase();
function compare(a,b) {
  return a.group-b.group || a.width-b.width || b.score-a.score ||
    b.raw[5]-a.raw[5] || (a.item.id < b.item.id ? -1 : a.item.id > b.item.id ? 1 : 0);
}
// Call only on authorized candidates, before pagination. No rows are dropped.
export function rank6n(rows,{term='',near=false,latest=false,since='',span=x=>x.span_chars,normalize=fold}={}) {
  if(typeof latest!=='boolean'||typeof term!=='string'||typeof near!=='boolean'||(since!==''&&!dateOK(since)))
    throw new TypeError('Invalid rank options');
  const q=normalize(term);
  return rows.map(item=>{
    const lex=item.routes.includes('text'), tag=item.routes.includes('tags');
    if(!lex&&!tag) throw new TypeError('Missing match route');
    const w=near && lex ? span(item) : null;
    const paired=w!=null && w!==Infinity;
    if(paired && (!Number.isSafeInteger(w)||w<1)) throw new TypeError('Invalid span');
    const day=item.session_date;
    const raw=[+lex,near?(paired?1:-1):0,+tag,
      since && dateOK(day) ? (day>=since?1:-1) : 0,
      +(paired && w<=80), +(q!=='' && normalize(item.title??'').includes(q))];
    const state=net(raw);
    const score=raw.concat(state).reduce((a,b)=>a+b,0);
    return {item,raw,state,score,group:lex?(tag?0:1):2,width:paired?w:Infinity};
  }).sort((a,b)=>{
    if(!latest)return compare(a,b);
    const group=a.group-b.group || Number.isFinite(b.width)-Number.isFinite(a.width);
    if(group)return group;
    const day=x=>dateOK(x.item.session_date)?x.item.session_date:'';
    const x=day(a),y=day(b);
    return x===y?compare(a,b):x>y?-1:1;
  }).map(({item,raw,state,score})=>({item,raw,state,score}));
}
