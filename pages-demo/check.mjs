import assert from "node:assert/strict";import {chromium} from "playwright";const browser=await chromium.launch({headless:true}),url=process.argv[2];
try{for(const viewport of [{width:1280,height:720},{width:375,height:812}]){
 const p=await browser.newPage({viewport});const errors=[];p.on("pageerror",e=>errors.push(String(e)));await p.goto(url);await p.locator("#board [data-square]").first().waitFor({state:"attached"});assert.equal(await p.locator("#board [data-square]").count(),32);
 assert.equal(await p.locator(".piece.black").count(),12);assert.equal(await p.locator(".piece.white").count(),12);assert.equal(await p.locator("#moves button").count(),7);
 const start=await p.locator("#fen").textContent();await p.getByRole("button",{name:"9-13",exact:true}).click();assert.match(await p.locator("#status").textContent(),/White to move/);assert.equal(await p.locator("#history li").textContent(),"9-13");
 await p.locator("#undo").click();assert.equal(await p.locator("#fen").textContent(),start);
 await p.locator("#preset").selectOption("branch");const branch=await p.locator("#fen").textContent();assert.match(await p.locator("#details").textContent(),/capture required/);
 await p.getByRole("button",{name:"Square 11, Black king",exact:true}).click();
 assert.equal(await p.getByRole("button",{name:"11x2",exact:true}).count(),1);assert.equal(await p.getByRole("button",{name:"11x18x25",exact:true}).count(),1);
 await p.getByRole("button",{name:"11x18x25",exact:true}).click();assert.equal(await p.locator("#history li").textContent(),"11x18x25");assert.equal(await p.locator(".piece.white").count(),1);
 await p.locator("#undo").click();assert.equal(await p.locator("#fen").textContent(),branch);
 await p.getByRole("button",{name:"11x2",exact:true}).click();assert.equal(await p.locator(".piece.white").count(),2);await p.locator("#reset").click();assert.equal(await p.locator("#fen").textContent(),branch);
 assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);assert.deepEqual(errors,[]);await p.close();
}}finally{await browser.close()}
console.log("Crownline native WASM: legal moves, branching paths, undo/reset and mobile verified");
