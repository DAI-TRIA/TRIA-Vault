// TRIA Vault 6N 0.1. Search and explicit local ingest. No third-party Rust crates.
mod db;
use std::{env,process};
type T=i8;
fn n6(w:[T;4],a:T,b:T)->T {
    let e=if a==b {1} else {-1};
    let m=match (a-b).abs(){0=>0,1=>-1,_=>1};
    (w[0]*e+w[1]*(a-b).signum()+w[2]*m+w[3]*(a+b).signum()).signum()
}
// C feature: evidence of opposite polarity cancels, unknown is neutral.
fn merge(a:T,b:T)->T {n6([0,0,0,1],a,b)}
// Two synchronous passes. Opposite pairs 0-5, 1-3, 2-4.
// Every edge carries signals in both directions. Preserve raw evidence.
const ADJ:[[usize;4];6]=[[1,3,2,4],[0,5,2,4],[0,5,1,3],[0,5,2,4],[0,5,1,3],[1,3,2,4]];
fn net(raw:[T;6])->[T;6]{
    let mut state=raw;
    for _ in 0..2 {
        let old=state;
        for (i,&[a,b,c,d]) in ADJ.iter().enumerate(){
            let flow=merge(merge(old[a],old[b]),merge(old[c],old[d]));
            state[i]=merge(raw[i],flow)
        }
    }
    state
}
// Minimum covering window in Unicode scalars. Overlapping occurrences count.
fn span(body:&str,a:&str,b:&str)->Option<usize>{
    if b.is_empty(){return None}
    let (mut x,mut y,mut best)=(None,None,None);
    let (na,nb)=(a.chars().count(),b.chars().count());
    for (i,(off,_)) in body.char_indices().enumerate(){
        let tail=&body[off..];
        if tail.starts_with(a){x=Some(i)}
        if tail.starts_with(b){y=Some(i)}
        if let (Some(u),Some(v))=(x,y){
            let w=(u+na).max(v+nb)-u.min(v);best=Some(best.map_or(w,|p:usize|p.min(w)));
        }
    }
    best
}
fn json(t:&str)->String{
    use std::fmt::Write;
    let mut s=String::from("\"");
    for c in t.chars(){match c{'"'=>s.push_str("\\\""),'\\'=>s.push_str("\\\\"),c if c<' '=>write!(s,"\\u{:04x}",c as u32).unwrap(),_=>s.push(c)}}
    s.push('"');s
}
const HELP:&str="vault6n 0.4.0
vault6n --db NEW --genre genre:KEY init
vault6n --db FILE --genre genre:KEY preview|ingest ID YYYY-MM-DD TITLE < body.txt
vault6n --db FILE find TERM (--genre genre:KEY | --all-genres)
    [--near WORD] [--tag KEY] [--since YYYY-MM-DD] [--nature real|fiction|mixed|unknown]
    [--limit N] [--offset N] [--baseline | --latest]
vault6n --db FILE show ID (--genre genre:KEY | --all-genres) [--nature TYPE]
find searches indexed records. --tag adds candidates. --since is a preference.
show returns the stored DB body. For verified source context use context_recall.py.";
fn run()->Result<(),String>{
    let mut args=env::args().skip(1);
    let (mut file,mut g,mut near,mut tag,mut since,mut nature)=
        (String::new(),String::new(),String::new(),String::new(),String::new(),String::new());
    let (mut all,mut base,mut limit,mut off)=(false,false,10usize,0usize);
    let mut latest=false;
    let mut pos=vec![];
    while let Some(a)=args.next(){
        let mut val=||args.next().filter(|s|!s.trim().is_empty()).ok_or("missing value");
        match a.as_str(){
            "-h"|"--help"=>{println!("{HELP}");return Ok(())},
            "--version"=>{println!("vault6n 0.4.0");return Ok(())},
            "--db"=>file=val()?,"--genre"=>g=val()?,"--all-genres"=>all=true,
            "--near"=>near=val()?,"--tag"=>tag=val()?,"--since"=>since=val()?,
            "--nature"=>nature=val()?,"--baseline"=>base=true,"--latest"=>latest=true,
            "--limit"=>limit=val()?.parse().map_err(|_|"bad limit")?,
            "--offset"=>off=val()?.parse().map_err(|_|"bad offset")?,
            "--"=>{pos.extend(args);break},
            _ if a.starts_with('-')=>return Err(format!("unknown option {a}")),
            _=>pos.push(a)
        }
    }
    if matches!(pos.first().map(String::as_str),Some("init"|"preview"|"ingest")){if all||file.is_empty()||latest||base||!near.is_empty()||!tag.is_empty()||!since.is_empty()||!nature.is_empty(){return Err(HELP.into())}return db::write(&file,&g,&pos)}
    if pos.len()!=2 || pos[1].trim().is_empty() || file.is_empty() || all!=g.is_empty() || (!all && !g.starts_with("genre:")) || limit==0{return Err(HELP.into())}
    if !matches!(nature.as_str(),""|"real"|"fiction"|"mixed"|"unknown"){return Err("bad nature".into())}
    let show=pos[0]=="show";
    if latest && (show||base){return Err(HELP.into())}
    if show && (base||!tag.is_empty()||!near.is_empty()||!since.is_empty()) {return Err(HELP.into())}
    if !show && pos[0]!="find"{return Err(HELP.into())}
    if !since.is_empty() && !date(&since){return Err("bad date".into())}
    let term=if show{pos[1].clone()}else{db::norm(&pos[1])?};
    if !near.is_empty(){near=db::norm(&near)?}
    let mut results=Vec::new();
    let (mut text_hits,mut tag_hits,mut both,mut paired)=(0,0,0,0);
    db::query(&file,show,[&term,&g,&nature,&tag],|row|{
        let [id,title,day,body,hit,tagged]=row;
        if show {println!("{}",body);return Ok(())}
        let lex=hit=="1";let matched=tagged=="1";
        text_hits+=lex as usize;tag_hits+=matched as usize;both+=(lex&&matched) as usize;
        let w=if lex{span(body,&term,&near)}else{None};
        paired+=w.is_some() as usize;
        let raw=[lex as T,
            if near.is_empty(){0}else if w.is_some(){1}else{ -1 },
            matched as T,
            if day.is_empty()||since.is_empty(){0}else if day>=since.as_str(){1}else{-1},
            if w.is_some_and(|z|z<=80){1}else{0},
            db::norm(title)?.contains(&term) as T];
        let state=net(raw);
        let score=state.iter().sum::<T>()+raw.iter().sum::<T>();
        let route=if lex&&matched{0}else if lex{1}else{2};
        let key=if base{(route,0,0,0)}else{(route,w.unwrap_or(usize::MAX),-score,-raw[5])};
        let sp=w.map_or("null".to_owned(),|z|z.to_string());
        let dated=date(day);
        let stamp=if dated{json(day)}else{"null".into()};
        let key=(route,latest&&!near.is_empty()&&w.is_none(),std::cmp::Reverse(if latest&&dated{day.to_owned()}else{String::new()}),key);
        let info=format!(r#"{{"id":{},"session_date":{stamp},"title":{},"text":{},"tag":{},"span":{},"raw":{:?},"net":{:?},"score":{}}}"#,json(id),json(title),lex,matched,sp,raw,state,score);
        results.push((key,id.to_owned(),info));Ok(())
    })?;
    if show{return Ok(())}
    results.sort_unstable();
    let list=results.iter().skip(off).take(limit).map(|x|x.2.as_str()).collect::<Vec<_>>().join(",");
    println!(r#"{{"total":{},"text_hits":{text_hits},"tag_hits":{tag_hits},"tag_only":{},"paired_records":{paired},"offset":{off},"limit":{limit},"results":[{list}],"provisional":true}}"#,results.len(),tag_hits-both);
    Ok(())
}
fn date(s:&str)->bool{
    if s.len()!=10||!s.is_ascii()||&s[4..5]!="-"||&s[7..8]!="-" {return false}
    let parse=|x:&str|x.parse::<u32>().unwrap_or(0);
    let (y,m,d)=(parse(&s[..4]),parse(&s[5..7]),parse(&s[8..]));
    y>0 && m>0 && m<=12 && d>0 && d<=[31,28+(y%4==0&&(y%100!=0||y%400==0)) as u32,31,30,31,30,31,31,30,31,30,31][m as usize-1] && format!("{y:04}-{m:02}-{d:02}")==s
}
fn main(){if let Err(e)=run(){eprintln!("{e}");process::exit(2)}}
#[cfg(test)] mod tests{
use super::*;
#[test]fn edges(){for (i,ns) in ADJ.iter().enumerate(){for (k,&j) in ns.iter().enumerate(){assert!(i!=j&&ADJ[j].contains(&i)&&!ns[..k].contains(&j))}}}
#[test]fn windows(){assert_eq!(span("初代の猫","初代","猫"),Some(4));assert_eq!(span("aaaa猫","aa","猫"),Some(3));assert_eq!(span("abc","ab","bc"),Some(3));assert_eq!(span("猫","猫","犬"),None)}
#[test]fn states(){for mut v in 0..729{let mut x=[0;6];for a in &mut x{*a=(v%3)as i8-1;v/=3}assert!(net(x).iter().all(|t|t.abs()<=1))}assert_eq!(net([0;6]),[0;6]);}
#[test]fn dates(){assert!(date("2024-02-29"));assert!(!date("2025-02-29"))}
#[test]fn unicode(){assert_eq!(db::norm("ＡＢＣßｶﾞ").unwrap(),"abcssガ")}
}
