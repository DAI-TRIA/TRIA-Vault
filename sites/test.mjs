import {strict as assert} from 'node:assert';
import {net,rank6n} from './vault6n.mjs';
import {createHash} from 'node:crypto';
const hash=createHash('sha256');
for(let i=0;i<729;i++){
  const x=Array.from({length:6},(_,k)=>Math.floor(i/3**k)%3-1);
  const y=net(x);
  assert.equal(y.length,6);
  assert(y.every(v=>[-1,0,1].includes(v)));
  assert.deepEqual(y,net(x.map(v=>-v||0)).map(v=>-v||0));
  hash.update(y.join(',')+'\n');
}
const digest=hash.digest('hex');
assert.equal(digest,'59dcbbd82f6e5a2b58836e4b932e209e235032e08c8756699a7f7f42516289ca');
const row=(id,title,span_chars,routes=['text'])=>Object.freeze({id,title,span_chars,routes});
const records=Object.freeze([row('a','Lab',null),row('b','Lab',10),
  row('c','Ｍｏｏｎ',10),row('d','Moon',null,['tags']),row('e','Lab',500,['text','tags'])]);
const opts={term:'moon',near:true};
const got=rank6n(records,opts);
assert.deepEqual(got.map(r=>r.item.id),['e','c','b','a','d']);
assert.deepEqual(rank6n([...records].reverse(),opts),got);
assert.deepEqual(got.map(r=>r.item.id).sort(),records.map(r=>r.id));
assert.equal(rank6n([{...records[0],session_date:'2020-01-01'}],{since:'2021-01-01'})[0].raw[3],-1);
assert.throws(()=>net([0,0,0,0,0,2]));
assert.throws(()=>rank6n(records,{since:'2026-02-29'}));
assert.throws(()=>rank6n(records,{...opts,span:()=>-1}));
assert.deepEqual(rank6n([]),[]);
console.log('PASS: 729 Rust reference states and synthetic ranking checks');
const ds=[['A','2026-12-30',5],['B','2026-12-01',3],['C','2026-12-31',null],['D',null,2],['E','2026-12-30',4]].map(([id,session_date,span_chars])=>({id,session_date,span_chars,routes:['text']}));
assert.deepEqual(rank6n(ds,{latest:true,near:true}).map(x=>x.item.id),['E','A','B','D','C']);
assert.deepEqual(rank6n(ds,{latest:true}).map(x=>x.item.id),['C','A','E','B','D']);
console.log('PASS: latest, ties, missing dates, paired priority');
