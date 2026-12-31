export type Candidate = {id:string, title?:string, routes:readonly string[], session_date?:string|null,span_chars?:number|null};
export function net(raw:readonly number[]):number[];
export function rank6n<T extends Candidate>(rows:readonly T[],options?:{
 term?:string,latest?:boolean,near?:boolean,since?:string,span?:(x:T)=>number|null|undefined,
 normalize?:(s:string)=>string
}):Array<{item:T,raw:number[],state:number[],score:number}>;
