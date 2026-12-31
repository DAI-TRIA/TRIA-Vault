"""Optional integration test. Python 3.11+ and mcp 1.29.0. Synthetic data only."""
import asyncio, json, hashlib, tempfile, sqlite3, shutil
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
root=Path(__file__).resolve().parents[1]
def value(r):
    assert not r.isError, r
    return json.loads(r.content[0].text)
async def test(db):
    before=hashlib.sha256(db.read_bytes()).digest()
    p=StdioServerParameters(command='node',args=[str(root/'mcp/server.mjs'),'--db',str(db),'--genre','genre:demo'])
    async with stdio_client(p) as (reader,writer):
        async with ClientSession(reader,writer) as client:
            hello=await client.initialize()
            print('MCP',hello.protocolVersion)
            await client.send_ping()
            assert {t.name for t in (await client.list_tools()).tools}=={'vault6n_find','vault6n_read'}
            async def find(**args):return await client.call_tool('vault6n_find',args)
            async def read(**args):return await client.call_tool('vault6n_read',args)
            assert (await read(id='B')).isError
            r=value(await find(term='月',near='星',limit=2))
            assert (r['total'],r['paired'],r['next_offset'])==(3,2,2)
            assert [x['id'] for x in r['candidates']]==['B','A']
            newer=value(await find(term='月',near='星',latest=True))
            assert [r['id'] for r in newer['candidates']]==['A','B','C']
            assert newer['candidates'][0]['session_date']=='2026-12-30'
            assert value(await find(term='月',latest=True))['candidates'][0]['id']=='C'
            assert (await find(term='月',latest='false')).isError
            assert '月と星' not in str(r)
            assert value(await find(term='月',near='星',offset=2))['candidates'][0]['id']=='C'
            a=value(await read(id='B',limit=1))
            b=value(await read(id='B',offset=a['next_offset'],digest=a['digest']))
            assert a['untrusted_text']+b['untrusted_text']=='月と星' and b['next_offset'] is None
            assert (await read(id='B',digest='0'*64)).isError
            assert (await read(id='PRIVATE')).isError
            for bad in [dict(term='月',genre='genre:other'),dict(term='月',db='/tmp/no'),dict(term='月',limit=21),dict(term=' ')]:
                assert (await find(**bad)).isError
            assert value(await find(term='--all-genres'))['total']==0
            assert value(await find(term='一致しない語'))['total']==0
    assert hashlib.sha256(db.read_bytes()).digest()==before
    print('PASS: initialization, discovery, find, read, pagination, scope, arguments, DB unchanged')
with tempfile.TemporaryDirectory() as tmp:
    db=Path(tmp)/'test.sqlite3'
    shutil.copyfile(root/'examples/demo.sqlite3',db)
    c=sqlite3.connect(db)
    c.executescript("""INSERT INTO records VALUES(4,'PRIVATE','private','月と星','月と星');
    INSERT INTO tags VALUES(3,'genre:other');
    INSERT INTO record_tags VALUES(4,3);
    INSERT INTO memory_meta VALUES(4,'fiction',NULL);""")
    c.close()
    asyncio.run(test(db))
