import {rank6n} from '../sites/vault6n.mjs';
import assert from 'node:assert/strict';
const rows=[
 {id:'A',title:'夜空',routes:['text'],span_chars:3},
 {id:'B',title:'月の観察',routes:['text'],span_chars:3},
 {id:'C',title:'雲の観察',routes:['text'],span_chars:null}
];
const results=rank6n(rows,{term:'月',near:true});
assert.deepEqual(results.map(r=>r.item.id),['B','A','C']);
console.table(results.map(r=>({id:r.item.id,title:r.item.title,score:r.score})));
