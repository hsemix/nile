import { confirm, toast } from '@nile/ui';
const $ = id => document.getElementById(id);
const escape = text => String(text).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
const paths = {
 home:'M3 10 12 3l9 7v10h-6v-6H9v6H3Z', grid:'M3 3h7v7H3ZM14 3h7v7h-7ZM3 14h7v7H3ZM14 14h7v7h-7Z',
 star:'m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9Z',
 button:'M3 6h18v12H3ZM8 12h8', text:'M4 5h16M12 5v15M8 20h8', check:'M4 4h16v16H4ZM7 12l3 3 7-7',
 slider:'M3 7h18M3 17h18M8 4v6M16 14v6', tabs:'M3 6h6v4h12v11H3ZM9 6h6v4M15 6h6v4',
 calendar:'M4 5h16v16H4ZM4 10h16M8 3v4M16 3v4M8 14h2M14 14h2M8 18h2', dialog:'M3 4h18v14H9l-5 4v-4H3ZM7 9h10M7 13h7',
 color:'M12 3a9 9 0 1 0 0 18h2a2 2 0 0 0 0-4h-1a2 2 0 0 1 0-4h4a4 4 0 0 0 4-4c0-3-5-6-9-6ZM7 8h.01M12 6h.01M17 8h.01M6 13h.01',
 layout:'M3 3h18v18H3ZM3 9h18M9 9v12', search:'M16 16l5 5M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0', chevron:'m9 5 7 7-7 7'
};
const icon = name => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${paths[name] || paths.grid}"/></svg>`;
function setupDataGrid() {
 const grid = document.getElementById('demo-grid');
 customElements.upgrade(grid);
 const filter = document.getElementById('grid-filter');
 const count = document.getElementById('grid-count');
 const output = document.getElementById('event-output');
 const names = ['Laptop stand', 'Wireless mouse', 'USB-C hub', 'Desk lamp', 'Notebook', 'Monitor arm', 'Keyboard', 'Headphones'];
 const groups = ['Accessories', 'Peripherals', 'Connectivity', 'Lighting', 'Stationery', 'Accessories', 'Peripherals', 'Audio'];
 const makeRows = () => Array.from({length: 1000}, (_, i) => ({
   id: i + 1, name: names[i % names.length] + ' ' + (Math.floor(i / names.length) + 1),
   category: groups[i % groups.length], price: (1200 + (i * 137) % 18000) / 100, stock: (i * 17 + 12) % 160
 }));
 let rows = makeRows();
 grid.columns = [
   {key:'id', title:'ID', width:64, type:'number'},
   {key:'name', title:'Product', minWidth:160},
   {key:'category', title:'Category', width:130},
   {key:'price', title:'Price ($)', width:100, type:'number', format:value=>value.toFixed(2)},
   {key:'stock', title:'Stock', width:90, type:'number', editable:true,
     validate:value=>(Number.isInteger(value) && value >= 0) || 'Enter a whole number, zero or greater'}
 ];
 const report = () => { count.textContent = grid.rowCount.toLocaleString() + ' rows · ' + grid.selectedCount + ' selected'; };
 const applyFilter = () => {
   const query = filter.value.trim().toLowerCase();
   grid.rows = rows.filter(row=>(row.name + ' ' + row.category).toLowerCase().includes(query));
   report();
 };
 grid.rows = rows;
 filter.addEventListener('input', applyFilter);
 grid.addEventListener('selectionchange', () => {
   report();
   output.textContent = grid.selectedCount ? 'Selected: ' + grid.selected.map(row=>row.name).join(', ') : 'Selection cleared.';
 });
 grid.addEventListener('sort', event => { output.textContent = 'Sorted by ' + event.detail.key + ' (' + event.detail.direction + ').'; });
 grid.addEventListener('cellchange', event => { output.textContent = event.detail.row.name + ': stock updated to ' + event.detail.value + '.'; });
 document.getElementById('grid-reset').onclick = () => {
   rows = makeRows(); filter.value = ''; grid.select(); grid.sortBy('id', 'asc');
   applyFilter(); grid.scrollToRow(0); output.textContent = 'Sample inventory reset.';
 };
 report();
}
const controls = [
 {id:'datagrid',name:'DataGrid',group:'Collections',icon:'grid',description:'Browse 1,000 inventory rows with sorting, filtering, selection, and inline editing.',markup:"<div class=\"grid-demo\">\n  <div class=\"grid-toolbar\">\n    <input id=\"grid-filter\" type=\"search\" placeholder=\"Filter products or categories\" aria-label=\"Filter products\">\n    <button id=\"grid-reset\">Reset sample</button>\n    <span id=\"grid-count\" role=\"status\"></span>\n  </div>\n  <nile-grid id=\"demo-grid\" key=\"id\" select=\"multiple\" striped row-height=\"36\" empty=\"No matching products\" empty-hint=\"Try a different product or category.\"></nile-grid>\n</div>",script:setupDataGrid,note:'Click a header to sort; drag its edge to resize. Use Ctrl/Cmd-click or Shift-click to select multiple rows. Double-click Stock, or press F2 on a stock cell, to edit; Enter saves and Escape cancels. Import "@nile/ui". Changes are limited to this sample and reset when you leave the page.'},
 {id:'button',name:'Button',group:'Basic input',icon:'button',description:'Trigger an action with standard, accent, and disabled buttons.',markup:'<button id="demo-button" class="primary">Click me</button>\n<button id="demo-secondary">Standard button</button>\n<button disabled>Disabled</button>',note:'Use a clear verb for the label. Disabled buttons retain their native disabled behavior.',events:{'demo-button': 'Accent button clicked','demo-secondary':'Standard button clicked'}},
 {id:'checkbox',name:'CheckBox',group:'Basic input',icon:'check',description:'Let people select one or more independent options.',markup:'<label><input id="demo-check" type="checkbox" checked> Receive notifications</label>\n<label><input type="checkbox" disabled> Unavailable</label>',event:'change',target:'demo-check',read:el=>el.checked?'Notifications enabled':'Notifications disabled'},
 {id:'radio',name:'RadioButton',group:'Basic input',icon:'check',description:'Choose one option from a mutually exclusive group.',markup:'<label><input type="radio" name="delivery" value="Standard" checked> Standard</label>\n<label><input type="radio" name="delivery" value="Express"> Express</label>',note:'Inputs with the same name form a group. Use arrow keys to move between choices.'},
 {id:'slider',name:'Slider',group:'Basic input',icon:'slider',description:'Choose a value along a continuous range.',markup:'<label for="demo-slider">Volume</label>\n<input id="demo-slider" type="range" min="0" max="100" value="40" aria-label="Volume">\n<output id="demo-value" for="demo-slider">40%</output>',event:'input',target:'demo-slider',read:el=>{ $('demo-value').textContent=el.value+'%'; return 'Volume: '+el.value+'%'; }},
 {id:'textbox',name:'TextBox',group:'Text',icon:'text',description:'Collect and edit a single line of text.',markup:'<label for="demo-text">Display name</label>\n<input id="demo-text" type="text" placeholder="Enter your name" maxlength="60">',event:'input',target:'demo-text',read:el=>el.value?'Hello, '+el.value:'Enter a name to try the control.'},
 {id:'password',name:'PasswordBox',group:'Text',icon:'text',description:'Keep entered characters visually concealed.',markup:'<label for="demo-password">Password</label>\n<input id="demo-password" type="password" placeholder="Enter a password" autocomplete="off">',note:'This sample does not store or send the entered value.'},
 {id:'select',name:'ComboBox',group:'Basic input',icon:'chevron',description:'Select an item from a compact list of choices.',markup:'<label for="demo-select">Color mode</label>\n<select id="demo-select"><option>System</option><option>Light</option><option>Dark</option></select>',event:'change',target:'demo-select',read:el=>'Selected: '+el.value,note:'This demonstrates a selection control; it does not change the gallery theme.'},
 {id:'tabs',name:'TabView',group:'Navigation',icon:'tabs',description:'Organize related content into distinct panels.',markup:'<nile-tabs id="demo-tabs">\n  <nile-tab label="Overview" name="overview">Your project at a glance.</nile-tab>\n  <nile-tab label="Activity" name="activity">No new activity. You are all caught up.</nile-tab>\n  <nile-tab label="Settings" name="settings">Project preferences appear here.</nile-tab>\n</nile-tabs>',event:'tabchange',target:'demo-tabs',read:(el,e)=>'Selected tab: '+e.detail.name,note:'Import "@nile/ui" to register nile-tabs and nile-tab.'},
 {id:'accordion',name:'Expander',group:'Navigation',icon:'tabs',description:'Reveal supporting content when it is needed.',markup:'<nile-accordion exclusive>\n  <nile-section heading="What is Nile?" open><p>A desktop UI engine built in Rust, using HTML, CSS, and JavaScript.</p></nile-section>\n  <nile-section heading="Do I need a browser?"><p>Nile draws its own interface. No webview is required.</p></nile-section>\n</nile-accordion>',note:'Import "@nile/ui". The exclusive attribute keeps one section open at a time.'},
 {id:'calendar',name:'CalendarView',group:'Date & time',icon:'calendar',description:'Pick a day from a month-by-month calendar.',markup:'<nile-calendar id="demo-calendar" value="2026-11-13"></nile-calendar>',event:'change',target:'demo-calendar',read:(el,e)=>'Selected date: '+e.detail.value,note:'Import "@nile/ui" to use nile-calendar. This example starts on November 13, 2026.'},
 {id:'dialog',name:'ContentDialog',group:'Dialogs & feedback',icon:'dialog',description:'Ask for confirmation before completing an action.',markup:'<button id="demo-dialog" class="primary">Show dialog</button>',note:'The example uses: await confirm("Remove this item from the preview?", { title: "Remove item?", ok: "Remove" }). Import confirm from "@nile/ui".'},
 {id:'toast',name:'Notification',group:'Dialogs & feedback',icon:'dialog',description:'Show brief feedback without interrupting a task.',markup:'<button id="demo-toast">Show notification</button>',note:'The example calls toast.success("Your changes have been saved."). Import toast from "@nile/ui".'},
 {id:'progress',name:'ProgressBar',group:'Dialogs & feedback',icon:'slider',description:'Communicate progress through a known amount of work.',markup:'<progress id="demo-progress" max="100" value="35" aria-label="Download progress"></progress>\n<button id="demo-advance">Advance progress</button>',note:'Each click advances by 15 points; reaching 100 restarts the sample on the next click.'},
 {id:'utilities',name:'Utility CSS',group:'Styles & layout',icon:'layout',description:'Compose layouts with the static Nile utility stylesheet.',markup:'<div class="flex items-center gap-4 p-6 border rounded-lg bg-subtle">\n  <span class="font-semibold">Ready to build</span>\n  <span class="text-muted">No build step needed.</span>\n</div>',note:'Include themes/utilities/nile.css directly. Utility classes are always available, including classes added dynamically.'},
 {id:'colors',name:'System colors',group:'Styles & layout',icon:'color',description:'Use semantic colors that follow the operating system.',markup:'<div class="palette">\n  <div class="swatch" style="background:Canvas;color:CanvasText;border:1px solid ButtonBorder">Canvas</div>\n  <div class="swatch" style="background:AccentColor;color:AccentColorText">AccentColor</div>\n  <div class="swatch" style="background:ButtonFace;color:ButtonText;border:1px solid ButtonBorder">ButtonFace</div>\n</div>',note:'The gallery follows the system color scheme. Prefer semantic roles to hard-coded colors in application controls.'}
];
const groups = [...new Set(controls.map(c=>c.group))];
let favorites=[];
try { const saved=JSON.parse(localStorage.getItem('nile-gallery-favorites') || '[]'); if(Array.isArray(saved)) favorites=saved.filter(id=>controls.some(c=>c.id===id)); } catch (_) {}
let current='home', query='', sourceOpen=false;
const say = message => {const out=$('event-output');if(out)out.textContent=message;$('announcement').textContent=message;};
const isActive=id=>current===id || controls.some(c=>c.id===current && c.group===id);
const navButton=(id,label,glyph)=>`<button class="nav-button ${isActive(id)?'active':''}" data-page="${escape(id)}"${isActive(id)?' aria-current="page"':''}>${icon(glyph)}<span>${escape(label)}</span></button>`;
function renderNav(){ $('navigation').innerHTML=navButton('home','Home','home')+navButton('all','All controls','grid')+navButton('favorites','Favorites','star')+'<div class="nav-group">CONTROL CATEGORIES</div>'+groups.map(g=>navButton(g,g,controls.find(c=>c.group===g).icon)).join(''); }
const card=c=>`<button class="control-card" data-page="${c.id}"><span class="control-icon">${icon(c.icon)}</span><h3>${c.name}</h3><p>${c.description}</p><span class="category-label">${c.group}</span></button>`;
function catalog(list){return list.length?'<div class="catalog">'+list.map(card).join('')+'</div>':`<div class="empty"><h2>${query?'No controls found':'Your collection starts here'}</h2><p class="muted">${query?'Try a control name or a category, such as Button or Navigation.':'Open a control and select Add to favorites to keep it here.'}</p>${query?'<button class="mt-4" data-action="clear">Clear search</button>':''}</div>`;}
function render(){
 renderNav();const detail=controls.find(c=>c.id===current);
 if(detail&&!query){
 $('content').innerHTML=`<div class="breadcrumb"><button class="link-button" data-page="all">All controls</button><span>›</span><button class="link-button" data-page="${detail.group}">${detail.group}</button></div><div class="page-top"><div><h1>${detail.name}</h1><p class="intro">${detail.description}</p></div><button class="favorite" data-action="favorite" aria-pressed="${favorites.includes(detail.id)}">${favorites.includes(detail.id)?'★ Favorited':'☆ Add to favorites'}</button></div><section class="sample"><div class="sample-heading"><h2>Interactive example</h2><span class="text-xs muted">Nile control</span></div><div class="live" id="live">${detail.markup}</div><div class="sample-footer"><span class="event-output" id="event-output" role="status">Try the control above.</span><button class="link-button" data-action="source" aria-expanded="${sourceOpen}" aria-controls="source">${sourceOpen?'Hide':'Show'} source</button></div><pre class="source" id="source" style="display:${sourceOpen?'block':'none'}"><code>${escape(detail.markup + (detail.script ? '\n\n<script type="module">\nimport "@nile/ui";\n' + detail.script.toString() + '\n' + detail.script.name + '();\n</script>' : ''))}</code></pre></section><h2>Usage notes</h2><p class="note">${escape(detail.note || 'Use standard HTML input events to respond to changes. The sample reports its current state below the control.')}</p>`;
 wire(detail);return;
 }
 let list=controls;
 if(query){const q=query.toLowerCase();list=list.filter(c=>(c.name+' '+c.group+' '+c.description).toLowerCase().includes(q));}
 else if(current==='favorites')list=list.filter(c=>favorites.includes(c.id));
 else if(groups.includes(current))list=list.filter(c=>c.group===current);
 const home=current==='home'&&!query;
 const title=query?'Search results':current==='home'?'Welcome to Nile Gallery':current==='all'?'All controls':current==='favorites'?'Favorites':current;
 $('content').innerHTML=`<div class="eyebrow">DESKTOP INTERFACES, BUILT WITH NILE</div><h1>${title}</h1><p class="intro mb-6">${query?'Results for “'+escape(query)+'”':home?'Explore the controls, patterns, and building blocks for your next desktop app.':'Try a control, inspect its source, and make it your own.'}</p>${home?`<section class="hero"><div class="hero-copy"><h2>Small engine.<br>Endless possibilities.</h2><p>Real controls. Live examples. Plain HTML, CSS, and JavaScript — all rendered by Nile.</p><button class="primary" data-page="all">Explore all controls →</button></div><div class="hero-art"><div class="art-tile one">${icon('layout')}</div><div class="art-tile two">${icon('button')}</div></div></section>`:''}<div class="section-heading"><h2>${home?'Start exploring':query?'Matching controls':'Control collection'}</h2><span>${list.length} ${list.length===1?'control':'controls'}</span></div>${catalog(list)}`;
}
function show(page){query='';$('search').value='';current=page;sourceOpen=false;render();$('main').scrollTop=0;}
function wire(c){
 if(c.script)c.script();
 if(c.events)for(const [id,message] of Object.entries(c.events))$(id).addEventListener('click',()=>say(message));
 if(c.target)$(c.target).addEventListener(c.event,e=>say(c.read(e.target,e)));
 if(c.id==='radio')$('live').addEventListener('change',e=>say('Delivery: '+e.target.value));
 if(c.id==='dialog')$('demo-dialog').onclick=async()=>{const yes=await confirm('Remove this item from the preview?',{title:'Remove item?',ok:'Remove'});say(yes?'Item removed from the preview.':'Action canceled.');};
 if(c.id==='toast')$('demo-toast').onclick=()=>{toast.success('Your changes have been saved.');say('Success notification shown.');};
 if(c.id==='progress')$('demo-advance').onclick=()=>{const p=$('demo-progress');const value=Number(p.getAttribute('value'));const next=value>=100?0:Math.min(100,value+15);p.setAttribute('value',String(next));say('Progress: '+next+'%');};
}
$('search-icon').innerHTML=icon('search');
$('search').addEventListener('input',e=>{query=e.target.value.trim();render();$('main').scrollTop=0;});
document.addEventListener('click',e=>{
 const page=e.target.closest('[data-page]');if(page){show(page.dataset.page);return;}
 const action=e.target.closest('[data-action]');if(!action)return;
 if(action.dataset.action==='clear'){query='';$('search').value='';render();$('search').focus();}
 if(action.dataset.action==='favorite'){const id=current;favorites=favorites.includes(id)?favorites.filter(f=>f!==id):[...favorites,id];try{localStorage.setItem('nile-gallery-favorites',JSON.stringify(favorites));}catch(_){}action.textContent=favorites.includes(id)?'★ Favorited':'☆ Add to favorites';action.setAttribute('aria-pressed',String(favorites.includes(id)));}
 if(action.dataset.action==='source'){sourceOpen=!sourceOpen;$('source').style.display=sourceOpen?'block':'none';action.textContent=sourceOpen?'Hide source':'Show source';action.setAttribute('aria-expanded',String(sourceOpen));}
});
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();$('search').focus();}if(e.key==='Escape'&&query){query='';$('search').value='';render();}});
if(typeof Window!=='undefined'&&Window.this){const sync=()=>{$('maximize').textContent=Window.this.state===Window.WINDOW_MAXIMIZED?'❐':'□';};Window.this.on('statechange',sync);sync();}
render();
console.log('Nile Gallery ready: '+controls.length+' controls');
