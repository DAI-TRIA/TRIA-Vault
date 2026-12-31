// Safe entry points over fixed SQL, bound strings and GNU libunistring.
use std::ffi::{c_void,c_char,CString};
type Ptr=*mut c_void;
#[link(name="libsqlite3.so.0",kind="dylib",modifiers="+verbatim")]
extern "C" {
 fn sqlite3_open_v2(f:*const c_char,p:*mut Ptr,flags:i32,vfs:*const c_char)->i32;
 fn sqlite3_close(p:Ptr)->i32;
 fn sqlite3_prepare_v2(p:Ptr,s:*const c_char,n:i32,q:*mut Ptr,t:*mut *const c_char)->i32;
 fn sqlite3_finalize(p:Ptr)->i32;
 fn sqlite3_bind_text(p:Ptr,i:i32,v:*const c_char,n:i32,d:Option<unsafe extern "C" fn(Ptr)>)->i32;
 fn sqlite3_step(p:Ptr)->i32;
 fn sqlite3_column_text(p:Ptr,i:i32)->*const u8;
 fn sqlite3_column_bytes(p:Ptr,i:i32)->i32;
}
#[link(name="libunistring.so.5",kind="dylib",modifiers="+verbatim")]
extern "C" {
 static uninorm_nfkc:u8;
 fn u8_normalize(form:*const u8,s:*const u8,n:usize,b:*mut u8,len:*mut usize)->*mut u8;
 fn u8_casefold(s:*const u8,n:usize,lang:*const c_char,form:*const u8,b:*mut u8,len:*mut usize)->*mut u8;
 fn free(p:Ptr);
}
pub fn norm(s:&str)->Result<String,String>{
 if s.is_empty(){return Ok(String::new())}
 // Both buffers are malloc-owned when resultbuf is null.
 unsafe {
  let mut n=0;
  let a=u8_normalize(std::ptr::addr_of!(uninorm_nfkc),s.as_ptr(),s.len(),std::ptr::null_mut(),&mut n);
  if a.is_null(){return Err("normalization failed".into())}
  let b=u8_casefold(a,n,std::ptr::null(),std::ptr::null(),std::ptr::null_mut(),&mut n);
  free(a.cast());
  if b.is_null(){return Err("casefold failed".into())}
  let v=std::slice::from_raw_parts(b,n).to_vec();free(b.cast());
  String::from_utf8(v).map_err(|_|"invalid UTF-8".into())
 }
}
struct Handle(Ptr);
impl Drop for Handle{fn drop(&mut self){unsafe{sqlite3_close(self.0);}}}
struct Stmt(Ptr);
impl Drop for Stmt{fn drop(&mut self){unsafe{sqlite3_finalize(self.0);}}}
const SCOPE:&str=" FROM records r JOIN memory_meta m USING(rid)
WHERE (?2='' OR EXISTS(SELECT 1 FROM record_tags rt JOIN tags t ON t.id=rt.tag_id WHERE rt.rid=r.rid AND t.key=?2))
AND (?3='' OR m.nature=?3) ";
pub fn query(file:&str,show:bool,params:[&str;4],mut emit:impl FnMut([&str;6])->Result<(),String>)->Result<(),String>{
 if !std::path::Path::new(file).is_file(){return Err("DB must be an existing regular file".into())}
 let path=CString::new(file).map_err(|_|"bad path")?;
 let sql=if show{
  format!("SELECT r.record_id,r.title,coalesce(m.session_date,''),r.body,0,0 {SCOPE} AND r.record_id=?1 AND ?4=''")
 }else{
  format!("SELECT r.record_id,r.title,coalesce(m.session_date,''),r.normalized,instr(r.normalized,?1)>0 AS lexical,
  (?4<>'' AND EXISTS(SELECT 1 FROM record_tags rt JOIN tags t ON t.id=rt.tag_id WHERE rt.rid=r.rid AND t.key=?4)) AS tagged {SCOPE} AND (lexical OR tagged)")
 };
 let sql=CString::new(sql).unwrap();
 // Keep all SQLITE_STATIC strings alive until Stmt is finalized.
 let values=params.iter().map(|v|CString::new(*v)).collect::<Result<Vec<_>,_>>().map_err(|_|"invalid argument")?;
 unsafe{
  let mut h=std::ptr::null_mut();
  let rc=sqlite3_open_v2(path.as_ptr(),&mut h,1,std::ptr::null()); // SQLITE_OPEN_READONLY
  let db=Handle(h);
  if rc!=0{return Err(format!("open failed {rc}"))}
  let mut ptr=std::ptr::null_mut();
  if sqlite3_prepare_v2(db.0,sql.as_ptr(),-1,&mut ptr,std::ptr::null_mut())!=0{return Err("unsupported DB schema".into())}
  let q=Stmt(ptr);
  for(i,v)in values.iter().enumerate(){
   if sqlite3_bind_text(q.0,i as i32+1,v.as_ptr(),-1,None)!=0{return Err("bind failed".into())}
  }
  let mut found=false;
  loop{
   match sqlite3_step(q.0){
    100=>{
     found=true;
     let mut row=["";6];
     for(i,dst)in row.iter_mut().enumerate(){
      let a=sqlite3_column_text(q.0,i as i32);
      if a.is_null(){return Err("missing data".into())}
      let n=sqlite3_column_bytes(q.0,i as i32);
      *dst=std::str::from_utf8(std::slice::from_raw_parts(a,n as usize)).map_err(|_|"invalid database text")?;
     }
     // No slice escapes the callback or survives a step.
     emit(row)?;
    }
    101=>break,
    e=>return Err(format!("SQLite step {e}"))
   }
  }
  if show&&!found{return Err("record not in scope".into())}
 }
 Ok(())
}

// Writable only for single-scope databases created by this kit.
impl Handle {
 fn exec(&self,sql:&str,args:&[&str])->Result<bool,String>{
  let sql=CString::new(sql).unwrap();
  let vals=args.iter().map(|s|CString::new(*s)).collect::<Result<Vec<_>,_>>().map_err(|_|"NUL")?;
  unsafe{
   let mut ptr=std::ptr::null_mut();
   if sqlite3_prepare_v2(self.0,sql.as_ptr(),-1,&mut ptr,std::ptr::null_mut())!=0{return Err("unsupported database".into())}
   let st=Stmt(ptr);
   for(i,v)in vals.iter().enumerate(){
    if sqlite3_bind_text(st.0,i as i32+1,v.as_ptr(),-1,None)!=0{return Err("bind failed".into())}
   }
   match sqlite3_step(st.0){100=>Ok(true),101=>Ok(false),e=>Err(format!("SQLite {e}"))}
  }
 }
}
pub fn write(file:&str,g:&str,args:&[String])->Result<(),String>{
 use std::io::Read;
 use std::os::unix::fs::OpenOptionsExt;
 if !g.starts_with("genre:")||g.len()<=6||!g[6..].bytes().all(|x|x.is_ascii_lowercase()||x.is_ascii_digit()||b"_-".contains(&x)){return Err("invalid genre".into())}
 let init=args.len()==1&&args[0]=="init";
 if init{std::fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(file).map_err(|_|"cannot create new DB")?;}
 if !std::path::Path::new(file).is_file(){return Err("expected kit DB".into())}
 let path=CString::new(file).map_err(|_|"bad file")?;
 let mut h=std::ptr::null_mut();
 let rc=unsafe{sqlite3_open_v2(path.as_ptr(),&mut h,if args[0]=="preview"{1}else{2},std::ptr::null())};
 let db=Handle(h);
 if rc!=0{return Err("open failed".into())}
 db.exec("PRAGMA trusted_schema=OFF",&[])?;
 if init{
  db.exec("BEGIN IMMEDIATE",&[])?;
  for sql in ["CREATE TABLE kit_v04(scope TEXT PRIMARY KEY)","CREATE TABLE records(rid INTEGER PRIMARY KEY,record_id TEXT UNIQUE NOT NULL,title TEXT,body TEXT,normalized TEXT)","CREATE TABLE memory_meta(rid INTEGER PRIMARY KEY,nature TEXT,session_date TEXT)","CREATE TABLE tags(id INTEGER PRIMARY KEY,key TEXT UNIQUE)","CREATE TABLE record_tags(rid INTEGER PRIMARY KEY,tag_id INTEGER)"]{db.exec(sql,&[])?;}
  db.exec("INSERT INTO kit_v04 VALUES(?)",&[g])?;
  db.exec("INSERT INTO tags VALUES(1,?)",&[g])?;
  db.exec("COMMIT",&[])?;
  println!("initialized");return Ok(())
 }
 if args.len()!=4{return Err("preview|ingest ID YYYY-MM-DD TITLE < body".into())}
 let (id,day,title)=(&args[1],&args[2],&args[3]);
 if id.is_empty()||id.len()>96||!id.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-".contains(&b))||!super::date(day)||title.trim().is_empty()||title.chars().count()>180{return Err("bad ID, date or title".into())}
 let mut body=String::new();
 std::io::stdin().take(131073).read_to_string(&mut body).map_err(|_|"invalid UTF8")?;
 if body.trim().is_empty()||body.len()>131072||body.contains('\0'){return Err("bad body".into())}
 let commit=args[0]=="ingest";
 db.exec(if commit{"BEGIN IMMEDIATE"}else{"BEGIN"},&[])?;
 if !db.exec("SELECT 1 FROM kit_v04 JOIN tags ON key=scope WHERE scope=? AND id=1",&[g])?{return Err("scope mismatch".into())}
 let exists=db.exec("SELECT 1 FROM records WHERE record_id=?",&[id])?;
 if exists&&!db.exec("SELECT 1 FROM records JOIN memory_meta USING(rid) WHERE record_id=? AND title=? AND session_date=? AND body=?",&[id,title,day,&body])?{return Err("ID conflict".into())}
 if commit&&!exists{
  let indexed=norm(&format!("{title}\n{body}"))?;
  db.exec("INSERT INTO records(record_id,title,body,normalized) VALUES(?,?,?,?)",&[id,title,&body,&indexed])?;
  db.exec("INSERT INTO memory_meta SELECT rid,'unknown',? FROM records WHERE record_id=?",&[day,id])?;
  db.exec("INSERT INTO record_tags SELECT rid,1 FROM records WHERE record_id=?",&[id])?;
 }
 db.exec("COMMIT",&[])?;
 println!(r#"{{"id":"{id}","dry_run":{},"changed":{},"existing":{exists}}}"#,!commit,commit&&!exists);
 Ok(())
}
