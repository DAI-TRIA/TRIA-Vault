// Print configuration only. This never changes a client's settings.
import {realpathSync,accessSync,constants} from 'node:fs';
import {fileURLToPath} from 'node:url';
const path=s=>fileURLToPath(new URL(s,import.meta.url));
const args=process.argv.slice(2);
const write=args.length===3&&args[2]==='--allow-ingest';
if(write)args.pop();
if(args.length!==0&&(args.length!==2||!/^genre:[a-z0-9_-]+$/.test(args[1]))){
 console.error('Usage: node mcp/config.mjs [DB genre:KEY]');process.exit(2);
}
accessSync(path('../rust/vault6n'),constants.X_OK);
const db=realpathSync(args[0]??path('../examples/demo.sqlite3'));
console.log(JSON.stringify({mcpServers:{'tria-vault-6n':{command:process.execPath,args:[
 path('./server.mjs'),'--db',db,'--genre',args[1]??'genre:demo',...(write?['--allow-ingest']:[])
]}}},null,2));
