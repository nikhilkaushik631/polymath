// Usage: node verify-browser.mjs <local Chrome debugging port> <evidence directory>
// Uses a new isolated browser context; never changes an existing tab or its storage.
import {mkdir, writeFile, readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const port = Number(process.argv[2]);
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('Expected local Chrome debugging port');
const output = resolve(process.argv[3] || 'artifacts/tool-review');
await mkdir(output, {recursive: true});
const info = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const socket = new WebSocket(info.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {socket.onopen = resolve; socket.onerror = reject;});
let next = 0;
const pending = new Map();
socket.onmessage = ({data}) => {
  const message = JSON.parse(data);
  if (!pending.has(message.id)) return;
  const entry = pending.get(message.id); pending.delete(message.id); clearTimeout(entry.timer);
  message.error ? entry.reject(new Error(JSON.stringify(message.error))) : entry.resolve(message.result);
};
function call(method, params = {}, sessionId) {
  return new Promise((resolve, reject) => {
    const id = ++next;
    const timer = setTimeout(() => {pending.delete(id);reject(new Error(`${method} timed out`));}, 15000);
    pending.set(id, {resolve,reject,timer});socket.send(JSON.stringify({id,method,params,sessionId}));
  });
}
const {browserContextId} = await call('Target.createBrowserContext');
const report = {status:'running', checks:[], captures:[]};
try {
  const {targetId} = await call('Target.createTarget',{url:'http://127.0.0.1:8791/', browserContextId});
  const {sessionId} = await call('Target.attachToTarget',{targetId,flatten:true});
  const run = async expression => {
    const result = await call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true},sessionId);
    if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails));
    return result.result.value;
  };
  const check = async (name,expression) => {
    const result = await run(expression);report.checks.push({name,result});
    if (!result || result.pass !== true) throw new Error(`${name}: ${JSON.stringify(result)}`);
  };
  for(let i=0;i<50;i++){if(await run('!!window.ToolReview'))break;await new Promise(r=>setTimeout(r,100));}
  await check('full inventory and descriptions',`(()=>({pass:TOOL_CATALOGUE.length===548&&document.querySelectorAll('.tool-card').length===548&&new Set(TOOL_CATALOGUE.map(t=>t.description)).size===548,categories:document.querySelectorAll('#categories button').length-1}))()`);
  await check('keep reject and focused control',`(()=>{const a=document.querySelector('.tool-card button');a.focus();a.click();document.querySelectorAll('.tool-card')[1].querySelector('[data-action=reject]').click();const d=ToolReview.getSnapshot().decisions;return{pass:d.filter(x=>x.state==='keep').length===1&&d.filter(x=>x.state==='reject').length===1&&document.activeElement.dataset.action==='keep'};})()`);
  await call('Page.reload',{},sessionId);
  for(let i=0;i<50;i++){await new Promise(r=>setTimeout(r,50));if(await run('!!window.ToolReview'))break;}
  await check('decisions survive reload',`(()=>({pass:ToolReview.getSnapshot().decisions.filter(x=>x.state!=='pending').length===2}))()`);
  await check('category and search filters',`(()=>{document.querySelector('[data-category=PDF]').click();const n=ToolReview.getVisibleIds().length;const s=document.querySelector('#search');s.value='merge';s.dispatchEvent(new Event('input'));return{pass:n===61&&ToolReview.getVisibleIds().length>0&&document.querySelectorAll('.tool-card').length===ToolReview.getVisibleIds().length,pdfCount:n,matches:ToolReview.getVisibleIds()};})()`);
  await check('bulk cancel apply and undo',`(()=>{document.querySelector('#clear-filters').click();const s=document.querySelector('#search');s.value='pdf';s.dispatchEvent(new Event('input'));const before=JSON.stringify(ToolReview.getSnapshot().decisions);document.querySelector('#keep-visible').click();const modal=document.querySelector('dialog').open;document.querySelector('#confirm-cancel').click();const cancel=JSON.stringify(ToolReview.getSnapshot().decisions)===before;document.querySelector('#keep-visible').click();document.querySelector('#confirm-apply').click();const changed=ToolReview.getSnapshot().decisions.filter(x=>x.state==='keep').length;document.querySelector('#undo').click();return{pass:modal&&cancel&&changed===62&&JSON.stringify(ToolReview.getSnapshot().decisions)===before,changed};})()`);
  await check('JSON CSV export and JSON import',`(async()=>{const blobs=[];const create=URL.createObjectURL;const click=HTMLAnchorElement.prototype.click;URL.createObjectURL=b=>{blobs.push(b);return create(b)};HTMLAnchorElement.prototype.click=function(){};document.querySelector('#export-json').click();document.querySelector('#export-csv').click();URL.createObjectURL=create;HTMLAnchorElement.prototype.click=click;const parsed=JSON.parse(await blobs[0].text());const csv=await blobs[1].text();const roundtrip=ToolReview.validateImport(JSON.stringify(parsed)).length===548;parsed.decisions.forEach(x=>x.state='pending');const dt=new DataTransfer();dt.items.add(new File([JSON.stringify(parsed)],'choices.json',{type:'application/json'}));const input=document.querySelector('#import-file');input.files=dt.files;input.dispatchEvent(new Event('change'));await new Promise(r=>setTimeout(r,80));const opened=document.querySelector('dialog').open;document.querySelector('#confirm-apply').click();const reset=ToolReview.getSnapshot().decisions.every(x=>x.state==='pending');return{pass:blobs.length===2&&roundtrip&&csv.trim().split('\\r\\n').length===549&&opened&&reset,jsonRows:parsed.decisions.length,csvRows:csv.trim().split('\\r\\n').length};})()`);
  await check('reject invalid import without changing choices',`(async()=>{const before=JSON.stringify(ToolReview.getSnapshot().decisions);const data=ToolReview.getSnapshot();data.decisions[0].id='unknown-tool';const dt=new DataTransfer();dt.items.add(new File([JSON.stringify(data)],'bad.json'));const input=document.querySelector('#import-file');input.files=dt.files;input.dispatchEvent(new Event('change'));await new Promise(r=>setTimeout(r,80));return{pass:!document.querySelector('dialog').open&&JSON.stringify(ToolReview.getSnapshot().decisions)===before&&document.querySelector('#announcement').textContent.startsWith('Import failed')};})()`);
  await check('empty state and recovery',`(()=>{document.querySelector('#search').value='nothing-matches-xyz';document.querySelector('#search').dispatchEvent(new Event('input'));const empty=!!document.querySelector('.empty-state');document.querySelector('.empty-state button').click();return{pass:empty&&document.querySelectorAll('.tool-card').length===548};})()`);
  const choices = JSON.parse(await readFile(new URL('../../docs/tool-scope/user-choices.json', import.meta.url), 'utf8'));
  await check('manual choices hide rejected cards without losing decisions', `(async()=>{const data=${JSON.stringify(choices)};const dt=new DataTransfer();dt.items.add(new File([JSON.stringify(data)],'choices.json',{type:'application/json'}));const input=document.querySelector('#import-file');input.files=dt.files;input.dispatchEvent(new Event('change'));await new Promise(r=>setTimeout(r,80));document.querySelector('#confirm-apply').click();document.querySelector('#clear-filters').click();const active=ToolReview.getVisibleIds().length;const select=document.querySelector('#status-filter');select.value='reject';select.dispatchEvent(new Event('change'));const rejected=ToolReview.getVisibleIds().length;select.value='keep';select.dispatchEvent(new Event('change'));const kept=ToolReview.getVisibleIds().length;document.querySelector('#clear-filters').click();const before=JSON.stringify(ToolReview.getSnapshot().decisions);document.querySelector('.tool-card [data-action=reject]').click();const removed=ToolReview.getVisibleIds().length===206;document.querySelector('#undo').click();return{pass:active===207&&rejected===341&&kept===10&&removed&&JSON.stringify(ToolReview.getSnapshot().decisions)===before&&ToolReview.getSnapshot().decisions.every((x,i)=>x.id===data.decisions[i].id&&x.state===data.decisions[i].state),active,rejected,kept};})()`);
  await run(`document.querySelector('#announcement').textContent='';`);
  for (const [name,width,height,theme] of [['desktop-light',1440,1000,'light'],['mobile-light',375,812,'light'],['mobile-dark',375,812,'dark'],['desktop-dark',1440,1000,'dark']]) {
    await call('Emulation.setDeviceMetricsOverride',{width,height,deviceScaleFactor:1,mobile:false},sessionId);
    await run(`if(document.documentElement.dataset.theme!==${JSON.stringify(theme)})document.querySelector("#theme-toggle").click();document.activeElement.blur();window.scrollTo(0,0);`);
    await check(`${name} no overflow`, `(()=>({pass:document.documentElement.scrollWidth<=innerWidth,width:innerWidth,scrollWidth:document.documentElement.scrollWidth}))()`);
    const {data} = await call('Page.captureScreenshot',{format:'jpeg',quality:75},sessionId);
    await writeFile(resolve(output,`${name}.jpg`),Buffer.from(data,'base64'));report.captures.push(`${name}.jpg`);
  }
  await call('Page.navigate',{url:'http://127.0.0.1:8791/all-tools.html'},sessionId);
  await new Promise(r=>setTimeout(r,150));
  await check('readable reference has all explanations',`(()=>({pass:document.querySelectorAll('dt').length===548&&document.querySelectorAll('dd').length===548}))()`);
  report.status='passed';
} catch(error) {report.status='failed';report.error=error.message;process.exitCode=1;}
finally{await call('Target.disposeBrowserContext',{browserContextId});socket.close();await writeFile(resolve(output,'report.json'),JSON.stringify(report,null,2)+'\n');console.log(JSON.stringify(report));}
