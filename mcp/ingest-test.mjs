import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {mkdtempSync,readFileSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {fileURLToPath} from 'node:url'
process.chdir(fileURLToPath(new URL('../',import.meta.url)))
const dir=mkdtempSync(tmpdir()+'/kit-'), db=dir+'/test.db'
try{
 const sh=(args,input='',fail=false,genre='genre:test',file=db)=>{
  const r=spawnSync('sh',['scripts/vault.sh',...args],{input,encoding:'utf8',env:{...process.env,VAULT_DB:file,VAULT_GENRE:genre}})
  assert.equal(r.status===0,!fail,r.stderr);return r.stdout
 }
 sh(['init']);sh(['init'],'',true)
 const args=['one','2026-01-01','古い'], body='Ｓｔｒａße 月\n二行目'
 const before=readFileSync(db)
 assert.ok(JSON.parse(sh(['preview',...args],body)).dry_run)
 assert.deepEqual(readFileSync(db),before)
 sh(['ingest',...args],body,true)
 const put=['ingest',...args,'--confirm']
 sh(put,body,true,'genre:demo','examples/demo.sqlite3')
 sh(put,body,true,'genre:other')
 assert.ok(JSON.parse(sh(put,body)).changed)
 assert.ok(JSON.parse(sh(put,body)).existing)
 sh(put,'conflict',true)
 sh(put,'a'.repeat(131073),true)
 sh(['preview','bad','2026-02-29','x'],body,true)
 assert.equal(sh(['read','one']),body+'\n')
 assert.equal(JSON.parse(sh(['find','strasse'])).total,1)
 const a={id:'two',day:'2026-12-31',title:'新しい',body:'月と星',confirm:false}
 const msgs=[['initialize',{protocolVersion:'2025-11-25'}],['notifications/initialized',{}],['tools/list',{}],
 ...[true,false,true,false,true].map((confirm,i)=>['tools/call',{name:'vault6n_ingest',arguments:{...a,confirm,...(i===2?{body:'changed'}:{})}}]),
 ['tools/call',{name:'vault6n_find',arguments:{term:'月',latest:true}}],['tools/call',{name:'vault6n_read',arguments:{id:'two'}}]]
 function run(write){
  const input=msgs.map(([method,params],i)=>JSON.stringify({jsonrpc:'2.0',method,params,...(i===1?{}:{id:i})})).join('\n')+'\n'
  const r=spawnSync(process.execPath,['mcp/server.mjs','--db',db,'--genre','genre:test',...(write?['--allow-ingest']:[])],{input,encoding:'utf8'})
  assert.equal(r.status,0,r.stderr)
  return Object.fromEntries(r.stdout.trim().split('\n').map(s=>{const m=JSON.parse(s);return [m.id,m.result]}))
 }
 assert.equal(run(false)[2].tools.length,2)
 const x=run(true),get=i=>JSON.parse(x[i].content[0].text)
 assert.equal(x[2].tools.length,3);assert.ok(x[3].isError&&x[5].isError)
 assert.ok(get(4).dry_run&&get(7).changed)
 assert.deepEqual(get(8).candidates.map(i=>i.id),['two','one'])
 assert.equal(get(9).untrusted_text,a.body)
 assert.equal(JSON.parse(sh(['latest','月'])).results[0].id,'two')
 console.log('CLI + MCP PASS')
}finally{rmSync(dir,{recursive:true,force:true})}
