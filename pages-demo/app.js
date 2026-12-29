const $=id=>document.getElementById(id), presets={start:"B:B1,2,3,4,5,6,7,8,9,10,11,12:W21,22,23,24,25,26,27,28,29,30,31,32",branch:"B:BK8,K11:W7,15,K22"};
let api,state,selected;
function call(op,arg=""){api.study_clear();for(const b of new TextEncoder().encode(arg)){if(!api.study_byte(b))throw new Error("Input not supported");}const n=api.study_call(op);const bytes=new Uint8Array(n);for(let i=0;i<n;i++)bytes[i]=api.study_output(i);return JSON.parse(new TextDecoder().decode(bytes));}
function apply(op,arg=""){const r=call(op,arg);state=r.state;selected=null;$("notice").textContent=r.ok?"":r.error;render();}
function button(txt,cls){const e=document.createElement("button");e.type="button";e.className=cls;e.textContent=txt;return e;}
function render(){
 const board=$("board");board.replaceChildren();let square=0;
 for(let row=0;row<8;row++)for(let col=0;col<8;col++){
  if((row+col)%2===0){let e=document.createElement("div");e.className="sq light";e.setAttribute("aria-hidden","true");board.append(e);continue;}
  const id=++square, bit=(1<<(id-1))>>>0, color=(state.black&bit)?"Black":(state.white&bit)?"White":null, king=!!(state.kings&bit);
  const sq=button("","sq"+(selected===id?" selected":"")+(state.legal.some(m=>m.path[0]===id)?" eligible":""));sq.dataset.square=id;sq.setAttribute("aria-label","Square "+id+(color?", "+color+(king?" king":" man"):", empty"));
  const num=document.createElement("small");num.textContent=id;sq.append(num);
  if(color){const piece=document.createElement("span");piece.className="piece "+color.toLowerCase();piece.textContent=king?"K":"";sq.append(piece);}
  sq.onclick=()=>{selected=selected===id?null:id;render();};board.append(sq);
 }
 $("status").textContent=state.outcome?(state.outcome.winner?state.outcome.winner+" wins":"Draw")+" · "+state.outcome.reason:state.side+" to move";
 $("details").textContent=state.legal.length+" complete legal turns"+(state.legal.some(m=>m.capture)?" · capture required":"");
 $("moves").replaceChildren();for(const move of state.legal.filter(m=>selected===null||m.path[0]===selected)){const b=button(move.text,"turn");b.onclick=()=>apply(2,move.text);$("moves").append(b);}
 $("history").replaceChildren();for(const turn of state.turns){const li=document.createElement("li");li.textContent=turn;$("history").append(li);}
 $("fen").textContent=state.fen;$("undo").disabled=!state.turns.length;
}
async function start(){try{const response=await fetch("crownline.wasm");if(!response.ok)throw Error("Missing native module");const result=await WebAssembly.instantiate(await response.arrayBuffer(),{});api=result.instance.exports;
 const source=await fetch("source.txt").then(r=>r.text());$("source").textContent="Native WASM source "+source.trim().slice(0,12)+" · offline study";
 $("preset").onchange=()=>apply(1,presets[$("preset").value]);$("reset").onclick=()=>apply(1,presets[$("preset").value]);$("undo").onclick=()=>apply(3);$("showAll").onclick=()=>{selected=null;render();};apply(1,presets.start);
}catch(e){$("source").textContent="Native engine unavailable: "+e.message;for(const id of ["preset","reset","undo","showAll"])$(id).disabled=true;}}start();
