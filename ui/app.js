import {programs, backupIcons, windowsApps, vendorIcon, driverGlyph, osIcon} from './icons.js';
import {helpCatalog, resolveHelp} from './help.js';

const $ = id => document.getElementById(id);
const main = $('main');
const ipcListeners = [];
const bridge = globalThis.ipc
  ? {
      postMessage(msg) { globalThis.ipc.postMessage(JSON.stringify(msg)); },
      addEventListener(type, fn) { if (type === 'message') ipcListeners.push(fn); }
    }
  : globalThis.chrome?.webview;
globalThis.__lapiReceive = data => { for (const fn of ipcListeners) fn({data}); };
const requests = new Map();
let requestId = 0;

function call(action, data = {}) {
  if (!bridge) return Promise.reject(new Error('Abrí esta interfaz con LapiFormateo.exe.'));
  return new Promise((resolve, reject) => {
    const id = ++requestId;
    requests.set(id, {resolve, reject});
    bridge.postMessage({id, action, data});
  });
}

const pages = {
  easy: ['Modo Fácil', 'e945'],
  home: ['Inicio', 'e80f'],
  backup: ['Crear respaldo', 'e8b7'],
  usb: ['USB booteable', 'e88e'],
  restore: ['Restaurar respaldo', 'e777'],
  folders: ['Carpetas de usuario', 'e8b7'],
  drivers: ['Controladores', 'e772'],
  apps: ['Programas', 'e71d'],
  windows: ['Ajustar Windows', 'e713'],
  activity: ['Actividad', 'e9d9']
};
const sets = Object.fromEntries(['backup', 'restore', 'folders', 'asus', 'updates', 'apps', 'inbox', 'tweaks', 'debloat', 'runtimes', 'postApps'].map(key => [key, new Set()]));
const state = {
  mode: 'easy', easyStep: 1, returnEasyStep: null, biosBrand: null,
  page: 'easy', tab: 'asus', windowsTab: 'debloat', usbTab: 'windows', appsTab: 'catalog', busy: false, scan: false, first: true,
  local: null, hardware: null, versions: null, inbox: null, asus: null, updates: null, installedApps: null,
  errors: {}, backupPath: '', folderPath: '', downloads: '', backupFilter: '', backupGroup: 'all',
  appFilter: '', appGroup: 'all', debloatGroup: 'all', installedFilter: '',
  showMissing: false, replace: false, snapshot: null, claimSnapshot: false, logs: [],
  iso: null, linuxImage: null, usbDrives: null, usbDisk: null, selfUpdate: null, wizard: null,
  planDraft: { debloatPreset: 'recommended', installGamingRuntimes: true, copyExe: true, usbSavedPath: '' },
  unattend: {
    bypassRequirements: true,
    bypassMicrosoftAccount: true,
    skipPrivacy: true,
    disableTelemetry: true,
    disableAiBloat: true,
    removeBloatApps: true,
    gamingPerformance: true,
    classicExplorer: true,
    copyAppToUsb: true,
    localUser: ''
  }
};

const h = value => String(value ?? '').replace(/[&<>"']/g, character => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
})[character]);
const icon = code => '<span class="fluent" aria-hidden="true">&#x' + code + ';</span>';
const identityMark = (asset, glyph = 'e8b7', kind = '') => {
  if (typeof asset === 'string' && asset.startsWith('svg:')) {
    return '<span class="identity-icon has-art" aria-hidden="true">' + osIcon(asset.slice(4)) + '</span>';
  }
  const art = typeof asset === 'string' && /^[a-z0-9-]+$/.test(asset);
  return '<span class="identity-icon' + (art ? ' has-art' : '') + '" aria-hidden="true">' +
    (art ? '<img alt="" width="24" height="24" src="icons/' + asset + '.png">' : icon(glyph)) +
    (art && kind ? '<span class="identity-type">' + icon(kind) + '</span>' : '') + '</span>';
};
const arrow = icon('e76c');
const status = (label, tone = '') => '<span class="pill ' + tone + '">' + h(label) + '</span>';
const pathText = path => '<span class="path">' + h(path) + '</span>';
const number = new Intl.NumberFormat('es-AR');
const dateFormat = new Intl.DateTimeFormat('es-AR', {dateStyle: 'medium', timeStyle: 'short'});
const gb = bytes => number.format(Math.round(bytes / 1073741824)) + ' GB';
const normVer = v => String(v || '').trim().replace(/^v/i, '').toLowerCase();
const hasUpdate = version => Boolean(version?.installed && version?.latest && version.installed !== 'Instalado' && normVer(version.installed) !== normVer(version.latest));

const pick = (group, id, label, disabled = false) =>
  '<input type="checkbox" data-group="' + group + '" data-id="' + h(id) + '" aria-label="' + h(label) + '"' +
  (sets[group].has(id) ? ' checked' : '') + (disabled ? ' disabled' : '') + '>';
const attrs = values => Object.entries(values).map(([key, value]) => ' data-' + key + '="' + h(value) + '"').join('');
const button = (label, action, type = 'secondary', glyph, data = {}, disabled = false) =>
  '<button class="button ' + type + '" data-action="' + action + '"' + attrs(data) + (disabled ? ' disabled' : '') + '>' +
  (glyph ? icon(glyph) : '') + h(label) + '</button>';
const helpBtn = (key, label = 'esta opción', title = '', desc = '') =>
  '<button type="button" class="help-btn" data-action="showHelp"' + attrs({key, title, desc}) +
  ' aria-label="¿Qué hace ' + h(label) + '?" title="Ver explicación detallada">?</button>';
const presetLabels = {recommended: 'Recomendado', gaming: 'Gaming', privacy: 'Privacidad', custom: 'Personalizado'};
const go = (label, page, type = 'secondary', glyph, tab) =>
  '<button class="button ' + type + '" data-page="' + page + '"' + (tab ? attrs({tab}) : '') + '>' + (glyph ? icon(glyph) : '') + h(label) + '</button>';
const heading = (title, text, extra = '') =>
  '<header class="page-heading"><div class="page-heading-row"><div class="page-heading-copy"><h1>' + h(title) + '</h1><p>' + h(text) + '</p></div>' +
  (extra ? '<div class="actions">' + extra + '</div>' : '') + '</div></header>';
const empty = (text, compact = false, glyph = 'e7c3') =>
  '<div class="panel empty' + (compact ? ' compact' : '') + '">' + (!compact ? icon(glyph) : '') + '<span>' + h(text) + '</span></div>';
const skeleton = (count = 5) =>
  '<div class="skeleton-list" aria-busy="true" aria-label="Cargando">' + '<div class="skeleton-bar"></div>'.repeat(count) + '</div>';

function table(label, headings, rows, emptyMessage = 'No hay elementos para mostrar.', group = null, loading = false) {
  if (loading) return skeleton(5);
  if (!rows.length) return empty(emptyMessage);
  const headCheck = group
    ? '<input type="checkbox" data-select-all="' + h(group) + '" aria-label="Seleccionar todos los visibles">'
    : '<span class="sr-only">Selección</span>';
  return '<div class="table-shell"><table aria-label="' + h(label) + '"><thead><tr><th scope="col" class="check-col">' + headCheck + '</th>' +
    headings.map(header => '<th scope="col">' + h(header) + '</th>').join('') + '</tr></thead><tbody>' + rows.join('') + '</tbody></table></div>';
}

const row = (group, id, label, cells, disabled = false) =>
  '<tr' + (disabled ? '' : ' class="selectable"') + '><td class="check-col">' + pick(group, id, label, disabled) + '</td>' +
  cells.map(cell => '<td>' + cell + '</td>').join('') + '</tr>';

const rowLabel = (label, caption = '', mark = '') => {
  const text = '<div class="row-main">' + h(label) + (caption ? '<small class="sub">' + h(caption) + '</small>' : '') + '</div>';
  return mark ? '<div class="identity">' + mark + text + '</div>' : text;
};

const search = (id, value, placeholder) =>
  '<div class="search-wrap">' + icon('e721') +
  '<input type="text" inputmode="search" class="search" id="' + id + '" aria-label="' + h(placeholder) + '" placeholder="' + h(placeholder) + '" value="' + h(value) + '">' +
  (value ? '<button class="search-clear" data-action="clearSearch" data-field="' + id + '" aria-label="Limpiar búsqueda" title="Limpiar">' + icon('e711') + '</button>' : '') +
  '</div>';

const pathButton = (label, field, path, glyph = 'e8b7') =>
  '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon(glyph) + '</span><div><strong>' + h(label) + '</strong><div>' +
  (path ? pathText(path) : '<span class="sub">Sin elegir</span>') + '</div></div></div>' +
  button('Cambiar', 'choosePath', 'secondary compact', 'e8b7', {field}) + '</div>';

function chips(items, current, action) {
  return '<div class="chip-row" role="group" aria-label="Filtrar categoría">' + items.map(([id, label, count]) =>
    '<button class="chip" data-action="' + action + '"' + attrs({id}) + ' aria-pressed="' + String(id === current) + '">' +
    h(label) + (count != null ? '<span class="chip-count">' + count + '</span>' : '') + '</button>'
  ).join('') + '</div>';
}

function diskCards(volumes) {
  if (!volumes?.length) return '';
  return '<div class="disk-grid">' + volumes.map(disk => {
    const used = Math.max(0, disk.size - disk.free);
    const pct = disk.size > 0 ? Math.min(100, Math.round((used / disk.size) * 100)) : 0;
    const label = disk.label || 'Disco local';
    return '<div class="disk-card"><div class="disk-head"><span class="disk-name">' + icon('eda2') +
      '<span class="disk-label">' + h(disk.root + ' ' + label) + '</span></span>' +
      (disk.separate === true ? status('Disco separado', 'good') : disk.separate === false ? status('Sistema', '') : '') +
      '</div><progress class="disk-meter' + (pct >= 85 ? ' high' : '') + '" value="' + pct + '" max="100" aria-label="Uso de ' + h(disk.root) + '"></progress>' +
      '<div class="disk-meta"><span>' + h(gb(disk.free)) + ' libres</span><span>' + pct + '% de ' + h(gb(disk.size)) + '</span></div></div>';
  }).join('') + '</div>';
}

function bar(group, controls, all = true) {
  const count = sets[group].size;
  return '<div class="selection-bar"><div class="actions"><span class="selection-count" data-count="' + group + '">' + count +
    (count === 1 ? ' seleccionado' : ' seleccionados') + '</span>' +
    (all ? button('Seleccionar visibles', 'select', 'ghost compact', null, {group}) : '') +
    button('Limpiar', 'clear', 'ghost compact', null, {group}) + '</div><div class="actions">' + controls + '</div></div>';
}
const jobButton = (label, action, type, glyph, group, enabled = true) =>
  button(label, action, type, glyph, {requires: group, available: String(enabled)}, !enabled || state.busy || !sets[group].size);

function navBadge(key) {
  if (key === 'backup' && state.local) {
    const n = state.local.backup.filter(t => t.present).length;
    return n ? '<span class="nav-badge">' + n + '</span>' : '';
  }
  if (key === 'restore' && (state.snapshot || state.hardware?.recent)) {
    return '<span class="nav-badge dot" title="Respaldo disponible"></span>';
  }
  if (key === 'drivers') {
    const n = (state.asus?.length || 0) + (state.updates?.length || 0);
    return n ? '<span class="nav-badge">' + n + '</span>' : '';
  }
  if (key === 'apps' && state.versions) {
    const updates = Object.values(state.versions).filter(hasUpdate).length;
    if (updates) return '<span class="nav-badge">' + updates + '</span>';
  }
  if (key === 'activity' && state.logs.length) {
    return '<span class="nav-badge">' + state.logs.length + '</span>';
  }
  return '';
}

function navigation() {
  const easyBtn = $('mode-easy');
  const advBtn = $('mode-adv');
  if (easyBtn) easyBtn.setAttribute('aria-pressed', String(state.mode === 'easy'));
  if (advBtn) advBtn.setAttribute('aria-pressed', String(state.mode === 'advanced'));

  if (state.mode === 'easy') {
    const steps = [
      [1, 'Sistema y USB', 'e88e'],
      [2, 'Respaldo', 'e8b7'],
      [3, 'Plan al USB', 'e74e'],
      [4, 'Arrancar del USB', 'e770'],
      [5, 'Post-Formateo', 'e73e']
    ];
    $('navigation').innerHTML = '<span class="nav-label">Asistente guiado</span>' +
      steps.map(([num, label, glyph]) =>
        '<button class="nav-button" data-action="easyStep" data-step="' + num + '"' +
        (state.page === 'easy' && state.easyStep === num ? ' aria-current="page"' : '') + '>' +
        icon(glyph) + '<span class="nav-text">' + h(label) + '</span></button>'
      ).join('') +
      '<span class="nav-label">Registro</span>' +
      '<button class="nav-button" data-page="activity"' + (state.page === 'activity' ? ' aria-current="page"' : '') + '>' +
      icon('e9d9') + '<span class="nav-text">Actividad</span>' + navBadge('activity') + '</button>';
    return;
  }

  const sections = [
    ['', ['home']], ['Antes de formatear', ['backup', 'usb']], ['Después de formatear', ['restore', 'folders', 'drivers', 'apps', 'windows']], ['', ['activity']]
  ];
  $('navigation').innerHTML = sections.map(([title, keys]) => (title ? '<span class="nav-label">' + title + '</span>' : '') +
    keys.map(key => '<button class="nav-button" data-page="' + key + '" aria-label="' + pages[key][0] + '" title="' + pages[key][0] + '">' +
      icon(pages[key][1]) + '<span class="nav-text">' + pages[key][0] + '</span>' + navBadge(key) + '</button>').join('')).join('');
}

function markPage() {
  navigation();
  for (const item of $('navigation').querySelectorAll('[data-page]')) {
    if (item.dataset.page === state.page) item.setAttribute('aria-current', 'page');
    else item.removeAttribute('aria-current');
  }
  $('breadcrumb').textContent = pages[state.page][0];
  $('scan').disabled = state.scan;
  $('scan').innerHTML = state.scan ? '<span class="spinner" aria-hidden="true"></span> Detectando…' : icon('e72c') + ' Actualizar detección';
  $('admin-pill').hidden = !state.local?.admin;
  const upd = $('update-btn');
  if (upd) {
    upd.hidden = !state.selfUpdate?.available;
    if (state.selfUpdate?.available) upd.innerHTML = icon('e896') + ' Actualizar a ' + h(state.selfUpdate.latest);
  }
  const retEasy = $('return-easy-btn');
  if (retEasy) {
    const showRet = state.mode === 'advanced' && state.returnEasyStep != null;
    retEasy.hidden = !showRet;
    if (showRet) retEasy.innerHTML = icon('e72b') + ' Volver al Modo Fácil (Paso ' + state.returnEasyStep + ')';
  }
  $('rail-status').textContent = state.scan ? 'Escaneo en curso' : state.hardware?.os || 'Detección sin conexión';
  $('rail-sub').textContent = state.scan ? 'Leyendo hardware y catálogos…' :
    state.hardware ? ('Build ' + state.hardware.build + (state.local?.admin ? ' · Admin' : '')) : 'Listo para explorar';
  $('rail-status').closest('.rail-footer').classList.toggle('pending', state.scan);
}

const biosCatalog = {
  ASUS: ['F8', 'Supr (Del) o F2', 'Presioná repetidamente F8 apenas encienda el PC para abrir el Boot Menu y elegir «UEFI: tu USB».'],
  MSI: ['F11', 'Supr (Del)', 'Presioná F11 al encender para el menú de arranque rápido y elegí la entrada UEFI del pendrive.'],
  Gigabyte: ['F12', 'Supr (Del)', 'Tocá F12 repetidamente en el logo de Gigabyte / AORUS y seleccioná tu USB en modo UEFI.'],
  ASRock: ['F11', 'F2 o Supr', 'Presioná F11 al iniciar para elegir el pendrive UEFI sin alterar el orden permanente de BIOS.'],
  Lenovo: ['F12', 'F2 / Fn+F2', 'Usá F12 en el logo de Lenovo (o el botón lateral Novo en notebooks).'],
  HP: ['F9', 'F10 o Esc', 'Presioná F9 al arrancar para Boot Device Options, o Esc para el menú de inicio.'],
  Dell: ['F12', 'F2', 'Presioná F12 en el logo de Dell para abrir el One-Time Boot Menu y elegir UEFI USB.'],
  Acer: ['F12', 'F2', 'Si F12 no responde, entrá con F2 a BIOS y activá «F12 Boot Menu» en la pestaña Main.']
};

function detectedBrandKey() {
  if (state.biosBrand && biosCatalog[state.biosBrand]) return state.biosBrand;
  const text = ((state.hardware?.manufacturer || '') + ' ' + (state.hardware?.board || '')).toLowerCase();
  if (text.includes('asus')) return 'ASUS';
  if (text.includes('msi') || text.includes('micro-star')) return 'MSI';
  if (text.includes('gigabyte') || text.includes('aorus')) return 'Gigabyte';
  if (text.includes('asrock')) return 'ASRock';
  if (text.includes('lenovo')) return 'Lenovo';
  if (text.includes('hp') || text.includes('hewlett')) return 'HP';
  if (text.includes('dell') || text.includes('alienware')) return 'Dell';
  if (text.includes('acer')) return 'Acer';
  return 'ASUS';
}

function folderDiagnosisCard(compact = false) {
  const sum = state.local?.folderSummary;
  const folders = state.local?.folders || [];
  if (!sum || !folders.length) return '';

  let badge, summaryText;
  if (sum.layout === 'all_separate') {
    badge = status('Todas en otro disco (' + sum.separateDrives.join(', ') + ')', 'good');
    summaryText = 'Tus ' + sum.separateCount + ' carpetas de usuario ya viven fuera de ' + sum.systemDrive + '. Al formatear ' + sum.systemDrive + ' quedan intactas: solo necesitás respaldar tus programas y configuraciones.';
  } else if (sum.layout === 'partial_separate') {
    badge = status(sum.separateCount + ' en otro disco · ' + sum.systemCount + ' en ' + sum.systemDrive, 'warn');
    summaryText = 'Tenés ' + sum.separateCount + ' carpeta(s) a salvo en ' + sum.separateDrives.join(', ') + ', pero ' + sum.systemCount + ' siguen en ' + sum.systemDrive + ' (se borran al formatear).';
  } else {
    badge = status('Todas en ' + sum.systemDrive + ' (se formatea)', 'warn');
    summaryText = 'Todas tus carpetas de usuario están actualmente en ' + sum.systemDrive + '. Marcá las que quieras conservar antes de formatear.';
  }

  const chipsHtml = folders.map(f => {
    const cls = f.cloud ? 'cloud' : f.onSystemDrive ? 'sys' : 'safe';
    const tag = f.cloud ? 'OneDrive' : (f.drive || sum.systemDrive);
    return '<span class="diag-chip ' + cls + '">' + icon(f.cloud ? 'e753' : f.onSystemDrive ? 'e7ba' : 'e73e') +
      '<strong>' + h(f.label) + '</strong><span>' + h(tag) + '</span></span>';
  }).join('');

  const useDriveBtn = sum.suggestedBackupOnFoldersDrive && state.backupPath !== sum.suggestedBackupOnFoldersDrive
    ? button('Guardar respaldo en ' + sum.primarySeparateDrive, 'useFolderDrive', 'secondary compact', 'eda2', {path: sum.suggestedBackupOnFoldersDrive})
    : (sum.suggestedBackupOnFoldersDrive && state.backupPath === sum.suggestedBackupOnFoldersDrive
        ? status('Destino ya en ' + sum.primarySeparateDrive, 'good') : '');

  return '<section class="panel diag-panel"><div class="layout-row"><div class="title-with-help"><strong>Configuración actual de carpetas de usuario</strong> ' +
    helpBtn('backup:diagnosis', 'Diagnóstico de carpetas') + '</div>' + badge + '</div>' +
    '<p class="sub">' + h(summaryText) + (sum.cloudCount ? ' (' + sum.cloudCount + ' administrada(s) por OneDrive).' : '') + '</p>' +
    '<div class="diag-grid">' + chipsHtml + '</div>' +
    (!compact && useDriveBtn ? '<div class="actions">' + useDriveBtn + '</div>' : '') +
    '</section>';
}

function easyDefaults() {
  const c = state.easyChoice ||= {};
  c.os ??= 'win11';
  c.usbStage ??= 'os';
  c.backup ??= state.snapshot ? 'done' : 'make';
  c.backupStage ??= 'pick';
  c.post ??= new Set(['debloat', 'runtimes', 'apps']);
  return c;
}

const choice = (key, value, current, glyph, title, text, extra = '') =>
  '<button class="choice" role="radio" data-action="easyChoose" data-key="' + key + '" data-value="' + value + '" aria-label="' + h(title) + '" aria-checked="' + String(current === value) + '">' +
  '<span class="choice-icon">' + glyph + '</span>' +
  '<span class="choice-body"><strong>' + h(title) + '</strong><small>' + text + '</small></span>' +
  '<span class="choice-mark" aria-hidden="true"></span></button>' + extra;

const toggleChoice = (value, on, glyph, title, text, disabled = false, action = 'easyToggle', extraData = '') =>
  '<button class="choice multi" role="checkbox" data-action="' + action + '" data-value="' + value + '"' + extraData + ' aria-label="' + h(title) + '" aria-checked="' + String(on && !disabled) + '"' + (disabled ? ' disabled' : '') + '>' +
  '<span class="choice-icon">' + glyph + '</span>' +
  '<span class="choice-body"><strong>' + h(title) + '</strong><small>' + text + '</small></span>' +
  '<span class="choice-mark" aria-hidden="true"></span></button>';

const pickRow = (group, id, on, mark, title, sub, disabled = false) =>
  '<button class="pick" role="checkbox" data-action="easyPick" data-group="' + group + '" data-id="' + h(id) + '" aria-label="' + h(title) + '" aria-checked="' + String(on) + '"' + (disabled ? ' disabled' : '') + '>' +
  '<span class="pick-mark" aria-hidden="true"></span>' + mark +
  '<span class="pick-body"><strong>' + h(title) + '</strong>' + (sub ? '<small>' + sub + '</small>' : '') + '</span></button>';

function pickGroups(group, items, groupOf, render, isOn = it => sets[group].has(it.id)) {
  const byGroup = new Map();
  for (const it of items) { const g = groupOf(it); if (!byGroup.has(g)) byGroup.set(g, []); byGroup.get(g).push(it); }
  return [...byGroup].map(([name, list]) => {
    const on = list.filter(isOn).length;
    return '<section class="pick-group"><header><strong>' + h(name) + '</strong><span class="pick-count">' + on + ' de ' + list.length + '</span>' +
      '<button class="link" data-action="easyPickGroup" data-group="' + group + '" data-name="' + h(name) + '" data-on="' + (on < list.length) + '">' + (on < list.length ? 'Marcar todo' : 'Desmarcar') + '</button></header>' +
      '<div class="pick-list">' + list.map(render).join('') + '</div></section>';
  }).join('');
}

function rulesFor(preset) {
  const rules = state.local?.debloat || [];
  if (preset === 'custom') return rules.filter(r => sets.debloat.has(r.id));
  if (preset === 'none') return [];
  return rules.filter(r => r.presets?.includes(preset));
}
function seedCustomFrom(preset) {
  if (preset === 'keep') return;
  sets.debloat.clear();
  const base = preset === 'custom' || preset === 'none'
    ? (state.local?.debloat || []).filter(r => r.presets?.length)
    : rulesFor(preset);
  for (const r of base) sets.debloat.add(r.id);
}
function postRules(preset) {
  const planIds = state.wizard?.plan?.debloatIds;
  if (preset === 'custom' && planIds?.length) return (state.local?.debloat || []).filter(r => planIds.includes(r.id));
  return rulesFor(preset);
}
function postAppList() {
  const ids = state.wizard?.plan?.selectedApps || [];
  const byId = new Map((state.local?.apps || []).map(a => [a.id, a]));
  return ids.map(id => ({id, name: byId.get(id)?.name || id, group: byId.get(id)?.group || 'Programas'}));
}
function backupMark(t) {
  const key = Object.keys(backupIcons || {}).find(k => (t.id + ' ' + t.label).toLowerCase().includes(k));
  return key ? identityMark(backupIcons[key], 'e8b7') : '<span class="identity-icon">' + icon('e8b7') + '</span>';
}
async function relaunchAdmin() {
  const c = easyDefaults();
  const session = {
    mode: state.mode, page: state.page, tab: state.tab, easyStep: state.easyStep,
    easyChoice: {...c, post: [...c.post]}, planDraft: state.planDraft, planDest: state.planDest,
    unattend: state.unattend, backupPath: state.backupPath, folderPath: state.folderPath, iso: state.iso, usbDisk: state.usbDisk,
    sets: Object.fromEntries(Object.entries(sets).map(([k, v]) => [k, [...v]]))
  };
  await call('saveSession', {data: session});
  try { await call('elevate', {}); }
  catch (e) { await call('loadSession').catch(() => null); throw new Error('No se pudo abrir como administrador. Si apareció el aviso de Windows, tocá «Sí».'); }
}
function applySession(x) {
  if (!x) return;
  for (const k of ['mode', 'page', 'tab', 'easyStep', 'planDraft', 'planDest', 'unattend', 'backupPath', 'folderPath', 'iso', 'usbDisk']) if (x[k] !== undefined && x[k] !== null) state[k] = x[k];
  if (x.easyChoice) state.easyChoice = {...x.easyChoice, post: new Set(x.easyChoice.post || [])};
  for (const [k, v] of Object.entries(x.sets || {})) if (sets[k]) { sets[k].clear(); v.forEach(id => sets[k].add(id)); }
}
function defaultPlanDest() {
  const usb = (state.usbDrives || []).find(d => d.letters?.length);
  return usb ? usb.letters[0].replace(/[:\\]+$/, '') + ':\\LapiFormateo' : '';
}

const unattendOptions = [
  ['bypassRequirements', 'e7ba', 'Saltar requisitos de hardware', 'Instala aunque la PC no tenga TPM 2.0, Secure Boot o 4 GB de RAM.'],
  ['bypassMicrosoftAccount', 'e77b', 'Usar cuenta local', 'Sin pedir cuenta de Microsoft ni internet durante la instalación.'],
  ['skipPrivacy', 'e72e', 'Saltear preguntas de privacidad', 'Responde que no a todo lo de ubicación, diagnóstico y anuncios.'],
  ['disableTelemetry', 'e9d9', 'Desactivar telemetría', 'Windows deja de mandar datos de uso a Microsoft.'],
  ['disableAiBloat', 'e99a', 'Quitar Copilot, Recall y Widgets', 'Saca las funciones de IA y el panel de noticias.'],
  ['removeBloatApps', 'e74d', 'Quitar apps preinstaladas', 'Candy Crush, noticias, clima, Solitario y similares.'],
  ['gamingPerformance', 'e7fc', 'Ajustes para juegos', 'Máximo rendimiento, sin Game DVR y menos procesos de fondo.'],
  ['classicExplorer', 'ec50', 'Menú de clic derecho clásico', 'Vuelve el menú completo de Windows 10, sin "Mostrar más opciones".'],
  ['copyAppToUsb', 'e8c8', 'Copiar LapiFormateo al USB', 'Para tenerlo a mano en el Windows nuevo.']
];

function easyStepUsb(c) {
  const iso = state.iso;
  const r = {next: ['Siguiente', 'e76c'], skip: ''};
  if (c.usbStage === 'custom') {
    const u = state.unattend;
    const allOn = unattendOptions.every(([k]) => u[k]);
    r.title = 'Elegí cómo querés que se instale';
    r.lead = 'Esto se graba en el USB y se aplica solo mientras se instala Windows. Marcá solo lo que quieras.';
    r.content = '<div class="wiz-toolbar"><span class="sub">' + unattendOptions.filter(([k]) => u[k]).length + ' de ' + unattendOptions.length + ' activadas</span>' +
      '<button class="link" data-action="easyUnattendAll" data-on="' + !allOn + '">' + (allOn ? 'Windows original (desmarcar todo)' : 'Marcar todo') + '</button></div>' +
      '<div class="choices two">' + unattendOptions.map(([k, g, t, d]) => toggleChoice(k, u[k], icon(g), t, h(d), false, 'easyUnattend')).join('') + '</div>' +
      (u.bypassMicrosoftAccount ? '<label class="wiz-field"><span>Nombre del usuario local</span><input class="text-input" id="usb-local-user" placeholder="Por ejemplo: Gonza" value="' + h(u.localUser || '') + '"></label>' : '');
    return r;
  }
  if (c.usbStage === 'drive') {
    const drives = state.usbDrives || [];
    r.title = 'Elegí el pendrive';
    r.lead = 'Se va a borrar todo lo que tenga. Usá uno de 8 GB o más.';
    r.content = drives.length
      ? '<div class="choices" role="radiogroup">' + drives.map(d =>
          choice('disk', String(d.number), String(state.usbDisk), icon('e88e'), d.friendlyName || ('Pendrive #' + d.number),
            gb(d.size) + ' · ' + h(d.letters?.length ? d.letters.join(', ') : 'sin letra') + (d.size < 7.5 * 1073741824 ? ' · <span class="warn-text">muy chico</span>' : ''))).join('') + '</div>'
      : '<div class="wiz-empty">' + icon('e88e') + '<strong>No hay ningún pendrive conectado</strong><span>Conectalo y tocá «Buscar de nuevo».</span></div>';
    r.content += '<p class="wiz-note">' + icon('e946') + 'ISO: ' + h(iso?.name || '—') + '. <button class="link" data-action="easyRefreshUsb">Buscar de nuevo</button></p>';
    r.next = ['Borrar y crear el USB', 'e88e'];
    r.disabled = state.usbDisk == null || !drives.some(d => d.number === state.usbDisk);
    return r;
  }
  r.title = '¿Qué querés instalar?';
  r.lead = 'LapiFormateo arma el pendrive de instalación. Primero elegí el sistema.';
  const isoBox = (c.os === 'win11' || c.os === 'win10')
    ? '<div class="iso-box' + (iso ? ' ok' : '') + '">' + (iso
        ? icon('e73e') + '<span><strong>ISO lista</strong><small>' + h(iso.name) + ' · ' + gb(iso.size) + '</small></span><button class="link" data-action="chooseIso">Cambiar</button>'
        : (state.isoWatch ? '<span class="spinner" aria-hidden="true"></span>' : icon('e896')) +
          '<span><strong>' + (state.isoWatch ? 'Esperando la descarga…' : 'Falta la imagen de Windows') + '</strong><small>' +
          (state.isoWatch ? 'Elegí idioma y «64 bits» en la página de Microsoft. Cuando termine de bajar a Descargas, la detecto sola.' : 'Te abro la página oficial de Microsoft para bajarla (unos 6 GB).') + '</small></span>' +
          '<button class="link" data-action="chooseIso">Ya la tengo</button>') + '</div>'
    : '';
  r.content = '<div class="choices two" role="radiogroup">' +
    choice('os', 'win11', c.os, osIcon('win11') || icon('e782'), 'Windows 11', 'El actual. Recomendado.') +
    choice('os', 'win10', c.os, osIcon('win10') || icon('e782'), 'Windows 10', 'Para PCs viejas o si lo preferís.') +
    choice('os', 'other', c.os, icon('e7f8'), 'Linux u otro sistema', 'Ubuntu, Mint, CachyOS, Batocera y versiones viejas de Windows.') +
    choice('os', 'have', c.os, icon('e73e'), 'Ya tengo el USB armado', 'Saltar este paso.') +
    '</div>' + isoBox;
  if (c.os === 'other') r.next = ['Abrir el creador avanzado', 'e8a7'];
  else if (c.os === 'have') r.next = ['Siguiente', 'e76c'];
  else if (!iso) r.next = state.isoWatch ? ['Abrir la página otra vez', 'e8a7'] : ['Bajar de Microsoft', 'e896'];
  return r;
}

function easyStepBackup(c) {
  const r = {next: ['Siguiente', 'e76c'], skip: ''};
  const sum = state.local?.folderSummary;
  const sys = sum?.systemDrive || 'C:\\';
  const items = (state.local?.backup || []).filter(t => t.present);
  if (c.backupStage === 'items') {
    if (!c.backupSeeded && items.length) { c.backupSeeded = true; if (!sets.backup.size) runPresetBackup('safe'); }
    const n = sets.backup.size;
    r.title = 'Marcá lo que querés guardar';
    r.lead = 'Encontramos ' + items.length + ' cosas con datos. Lo que está en ' + sys + ' se borra al formatear; lo que ya está en otro disco queda a salvo.';
    r.content = '<div class="pathbox wiz-dest"><div class="pathbox-info"><span class="pathbox-icon">' + icon('eda2') + '</span><div><strong>Guardar en</strong><div>' +
      (state.backupPath ? pathText(state.backupPath) : '<span class="warn-text">Elegí una carpeta en otro disco</span>') + '</div></div></div>' +
      button(state.backupPath ? 'Cambiar' : 'Elegir', 'choosePath', 'secondary compact', 'e8b7', {field: 'backupPath'}) + '</div>' +
      '<div class="wiz-toolbar"><div class="chip-row">' +
      [['safe', 'Todo lo de ' + sys], ['essential', 'Navegadores e IA'], ['gaming', 'Juegos y periféricos'], ['dev', 'Desarrollo'], ['none', 'Nada']].map(([k, l]) =>
        '<button class="chip" data-action="easyBackupPreset" data-preset="' + k + '">' + h(l) + '</button>').join('') +
      '</div><span class="sub">' + n + ' marcadas</span></div>' +
      (items.length ? pickGroups('backup', items, it => it.group, it => pickRow('backup', it.id, sets.backup.has(it.id),
          identityMark(backupIcons[it.id], it.custom ? 'e8a5' : 'e8b7'), it.label,
          (!it.onSystemDrive && it.drive ? '<span class="good-text">A salvo en ' + h(it.drive) + '</span> · ' : '') + (it.running?.length ? '<span class="warn-text">En uso: ' + h(it.running.join(', ')) + '</span> · ' : '') + '<span class="path">' + h(it.path) + '</span>'))
        : '<div class="wiz-empty">' + icon('e721') + '<strong>Buscando tus datos…</strong></div>') +
      '<p class="wiz-note">' + icon('e710') + '¿Falta algo? <button class="link" data-action="add" data-directory="true">Agregar una carpeta</button> o <button class="link" data-action="add">un archivo</button>.</p>';
    r.next = ['Guardar ' + n + ' elementos', 'e74e'];
    r.disabled = !n || !state.backupPath;
    return r;
  }
  r.title = 'Guardá tus cosas antes de borrar';
  r.lead = 'Encontramos ' + items.length + ' lugares con datos (navegadores, chats, juegos, configuraciones, carpetas personales). Todo lo que esté en ' + sys + ' se borra al formatear.';
  const safeNote = sum?.layout === 'all_separate' ? 'Tus carpetas personales ya están en otro disco: quedan a salvo.' : sum ? sum.systemCount + ' carpeta(s) personal(es) siguen en ' + sys + '.' : '';
  r.content = '<div class="choices" role="radiogroup">' +
    choice('backup', 'make', c.backup, icon('e8b7'), 'Elegir qué guardar', 'Te muestro todo lo que encontré y marcás lo que quieras conservar.') +
    choice('backup', 'done', c.backup, icon('e73e'), 'Ya hice el respaldo', state.snapshot ? 'Respaldo de esta sesión: ' + number.format(state.snapshot.files) + ' archivos.' : 'Lo hiciste antes o por tu cuenta.') +
    choice('backup', 'skip', c.backup, icon('e711'), 'No necesito respaldo', 'Seguir sin guardar nada. Lo que esté en ' + h(sys) + ' se pierde.') +
    '</div>' + (safeNote ? '<p class="wiz-note">' + icon('e946') + h(safeNote) + '</p>' : '');
  return r;
}

function easyStepPlan(c, wiz) {
  const r = {next: ['Siguiente', 'e76c'], skip: ''};
  const preset = state.planDraft.debloatPreset;
  const saved = state.planDraft.usbSavedPath || wiz?.planPath;
  const catalog = (state.local?.apps || []).filter(a => state.versions?.[a.id]?.installed);
  if (!c.appsSeeded && catalog.length) { c.appsSeeded = true; for (const a of catalog) sets.apps.add(a.id); }
  const chosen = catalog.filter(a => sets.apps.has(a.id)).length;
  const rules = state.local?.debloat || [];
  const included = new Set(rulesFor(preset).map(x => x.id));
  if (!state.planDest) state.planDest = defaultPlanDest();
  r.title = 'Armá el plan para después de formatear';
  r.lead = 'Esto se guarda en el pendrive junto con LapiFormateo. Cuando lo abras en el Windows nuevo, baja e instala lo que elijas acá y deja Windows como lo configures.';
  const descs = {
    recommended: 'Lo seguro: telemetría, publicidad y apps de relleno.',
    gaming: 'Recomendado + rendimiento para juegos.',
    privacy: 'Recomendado + bloqueos extra de rastreo y Copilot.',
    custom: 'Vos elegís cada ajuste, uno por uno.',
    none: 'No tocar nada de Windows.'
  };
  const presetSummary = preset === 'none'
    ? 'No se va a cambiar ningún ajuste de Windows.'
    : (presetLabels[preset] || preset) + ' aplica <strong>' + included.size + ' de ' + rules.length + '</strong> ajustes, los marcados abajo.' +
      (preset !== 'custom' ? ' Tocá cualquiera para armar el tuyo a partir de este.' : '');
  r.content = '<h3 class="wiz-sub">¿Cómo querés que quede Windows?</h3><div class="choices five" role="radiogroup">' +
    choice('preset', 'recommended', preset, icon('e73e'), 'Recomendado', descs.recommended) +
    choice('preset', 'gaming', preset, icon('e7fc'), 'Gaming', descs.gaming) +
    choice('preset', 'privacy', preset, icon('e72e'), 'Privacidad', descs.privacy) +
    choice('preset', 'custom', preset, icon('e713'), 'Personalizado', descs.custom) +
    choice('preset', 'none', preset, icon('e711'), 'Sin cambios', descs.none) +
    '</div>' +
    (rules.length && preset !== 'none'
      ? '<p class="wiz-note">' + icon('e946') + '<span>' + presetSummary + '</span></p>' +
        pickGroups('debloat', rules, x => x.group, x => pickRow('debloat', x.id, included.has(x.id), icon('e713'), x.label,
          h(x.description) + (x.requiresAdmin ? ' · <span class="warn-text">Admin</span>' : '')), x => included.has(x.id))
      : '') +
    '<label class="wiz-check"><input id="plan-runtimes" type="checkbox"' + (state.planDraft.installGamingRuntimes ? ' checked' : '') + '> <span>Instalar también las librerías para juegos (DirectX, Visual C++ y .NET)</span></label>' +
    '<h3 class="wiz-sub">¿Qué programas reinstalar? <span class="sub">' + chosen + ' de ' + catalog.length + ' · se bajan en el Windows nuevo</span></h3>' +
    (catalog.length ? pickGroups('apps', catalog, a => a.category || a.group || 'Programas', a => pickRow('apps', a.id, sets.apps.has(a.id), identityMark(programs[a.id], 'e71d'), a.name, h(({Official: 'Sitio oficial', Store: 'Microsoft Store', MsStore: 'Microsoft Store'})[a.source] || a.source || '')))
      : '<div class="wiz-empty">' + icon('e71d') + '<strong>No encontramos programas del catálogo instalados.</strong><span>Podés elegirlos después en Programas.</span></div>') +
    '<h3 class="wiz-sub">¿Dónde guardarlo?</h3>' +
    '<div class="pathbox wiz-dest"><span class="pathbox-icon">' + icon('e88e') + '</span><span><strong>' + (state.planDest ? 'Guardar en' : 'Elegí el pendrive') + '</strong><code>' + h(state.planDest || 'Conectá el USB o elegí una carpeta') + '</code></span>' +
    '<button class="button secondary" data-action="easyPlanDest">' + icon('ed25') + 'Cambiar</button></div>' +
    (saved ? '<p class="wiz-note ok">' + icon('e73e') + 'Plan guardado en ' + h(saved) + '. <button class="link" data-action="savePlanToUsb">Guardar de nuevo</button></p>' : '');
  r.next = saved ? ['Siguiente', 'e76c'] : ['Guardar el plan', 'e74e'];
  if (!saved) r.skip = '<button class="button ghost" data-action="easyStep" data-step="4">Saltar</button>';
  return r;
}

function easy() {
  const step = state.easyStep;
  const wiz = state.wizard;
  const plan = wiz?.plan;
  const c = easyDefaults();
  const stepNames = ['Sistema y USB', 'Respaldo', 'Plan al USB', 'Arrancar del USB', 'Post-Formateo'];

  const progress = '<div class="wiz-progress" role="tablist" aria-label="Pasos">' + stepNames.map((name, i) => {
    const n = i + 1;
    return '<button class="wiz-seg' + (n < step ? ' done' : n === step ? ' active' : '') + '" data-action="easyStep" data-step="' + n + '" title="' + h(name) + '" aria-label="Paso ' + n + ': ' + h(name) + '"' + (n === step ? ' aria-current="step"' : '') + '><i></i><span>' + h(name) + '</span></button>';
  }).join('') + '</div>';

  const banner = wiz?.formattedDetected && step !== 5
    ? '<button class="wiz-banner" data-action="easyStep" data-step="5">' + icon('e73e') +
      '<span><strong>Detectamos que este equipo se formateó.</strong> Tu plan de ' + h(plan?.sourceBoard || 'la PC anterior') + ' está listo: saltá directo al último paso.</span>' + icon('e76c') + '</button>'
    : '';

  let r = {next: ['Siguiente', 'e76c'], skip: ''};
  if (step === 1) r = easyStepUsb(c);
  else if (step === 2) r = easyStepBackup(c);
  else if (step === 3) r = easyStepPlan(c, wiz);
  else if (step === 4) {
    const brand = detectedBrandKey();
    const [bootKey, biosKey] = biosCatalog[brand];
    r.title = 'Reiniciá y arrancá desde el USB';
    r.lead = 'Con el pendrive conectado, reiniciá la PC y apretá varias veces esta tecla apenas aparezca el logo:';
    r.content = '<div class="wiz-key"><kbd>' + h(bootKey) + '</kbd><span><strong>Tecla del menú de arranque</strong><em>En la lista, elegí «UEFI: tu pendrive».</em><small>Si no aparece el menú, entrá a la BIOS con ' + h(biosKey) + '.</small></span></div>' +
      '<div class="chip-row wiz-brands"><span class="sub">Placa:</span>' + Object.keys(biosCatalog).map(b =>
        '<button class="chip" data-action="setBiosBrand" data-brand="' + b + '" aria-pressed="' + String(b === brand) + '">' + b + '</button>').join('') + '</div>' +
      '<ol class="wiz-steps">' +
      '<li>En el instalador, borrá <strong>solo la partición de Windows</strong>. No toques el disco donde está tu respaldo.</li>' +
      '<li>Cuando arranque el Windows nuevo, abrí <strong>LapiFormateo.exe</strong> desde el pendrive.</li>' +
      '<li>Se va a abrir solo en el último paso para terminar de dejar todo listo.</li></ol>' +
      (state.firmware?.uefi
        ? '<div class="wiz-action-row">' + icon('e7e8') + '<span><strong>¿No llegás a apretar la tecla?</strong><small>Tu PC es UEFI: LapiFormateo la reinicia y entra directo a la BIOS. Ahí elegí el pendrive en «Boot Override» o «Boot Menu».</small></span>' +
          '<button class="button secondary" data-action="easyBios">' + icon('e777') + 'Reiniciar en la BIOS</button></div>'
        : '') +
      '<div class="wiz-guide">' + (state.guide?.svg ? '<div class="wiz-qr" aria-hidden="true">' + state.guide.svg + '</div>' : '') +
      '<span><strong>Guía paso a paso en el celular</strong><small>Escaneá el código y tené a mano cómo instalar Windows mientras la PC está reiniciando: qué tocar en cada pantalla, qué partición borrar y qué hacer al final.</small>' +
      '<button class="link" data-action="openGuide">Abrir la guía en PDF acá</button></span></div>';
  } else {
    const admin = Boolean(state.local?.admin);
    const presetName = plan?.debloatPreset || state.planDraft.debloatPreset;
    const apps = postAppList();
    const targets = state.snapshot?.targets || [];
    if (!c.postSeeded && (apps.length || targets.length)) {
      c.postSeeded = true;
      for (const a of apps) sets.postApps.add(a.id);
      for (const t of targets) if (t.path) sets.restore.add(t.id);
      if (targets.length) c.post.add('restore');
    }
    const ruleCount = postRules(presetName).length;
    const debloatTitle = 'Optimizar Windows (perfil ' + (presetLabels[presetName] || presetName) + ', ' + ruleCount + ' ajustes)';
    const appsOn = apps.filter(a => sets.postApps.has(a.id)).length;
    const restoreOn = targets.filter(t => sets.restore.has(t.id)).length;
    r.title = 'Dejá el Windows nuevo listo';
    r.lead = 'Marcá lo que querés que haga ahora y elegí el detalle de cada cosa. Lo hacemos todo de una, en orden.';
    r.content = '<div class="choices">' +
      (presetName !== 'none'
        ? (admin
          ? toggleChoice('debloat', c.post.has('debloat'), icon('e713'), debloatTitle, 'Quita telemetría, publicidad y apps de relleno. Se puede deshacer.')
          : '<div class="choice need-admin"><span class="choice-icon">' + icon('e713') + '</span><span class="choice-body"><strong>' + h(debloatTitle) + '</strong><small>Necesita abrir LapiFormateo como administrador. Lo que ya marcaste se mantiene.</small></span>' +
            '<button class="button primary" data-action="relaunchAdmin">' + icon('e7ef') + 'Relanzar como admin</button></div>')
        : '') +
      (targets.length
        ? toggleChoice('restore', c.post.has('restore'), icon('e777'), 'Restaurar mi respaldo (' + restoreOn + ' de ' + targets.length + ')', 'Devuelve tus datos a su lugar. Lo que ya exista no se pisa.') +
          (c.post.has('restore') ? '<div class="post-detail">' + pickGroups('restore', targets, t => t.group || 'Otros', t => pickRow('restore', t.id, sets.restore.has(t.id), backupMark(t), t.label,
            t.path ? '<span class="path">' + h(t.path) + '</span>' : '<span class="warn-text">Sin destino: elegilo en Avanzado › Restaurar</span>', !t.path)) + '</div>' : '')
        : '') +
      (apps.length
        ? toggleChoice('apps', c.post.has('apps'), icon('e71d'), 'Reinstalar programas (' + appsOn + ' de ' + apps.length + ')', 'Se bajan ahora de su fuente oficial e instalan solos.') +
          (c.post.has('apps') ? '<div class="post-detail">' + pickGroups('postApps', apps, a => a.group, a => pickRow('postApps', a.id, sets.postApps.has(a.id), identityMark(programs[a.id], 'e71d'), a.name, '')) + '</div>' : '')
        : '') +
      toggleChoice('runtimes', c.post.has('runtimes'), icon('e7fc'), 'Librerías para juegos', 'DirectX, Visual C++ 2005–2022, .NET 8, XNA y OpenAL.') +
      '</div>' +
      (!targets.length ? '<p class="wiz-note">' + icon('e777') + 'No encontramos tu respaldo todavía. <button class="link" data-action="easyFindBackup">Buscarlo</button></p>' : '') +
      '<p class="wiz-note">' + icon('e946') + 'También podés <button class="link" data-action="jumpAdv" data-target="folders">mover tus carpetas</button>, ' +
      '<button class="link" data-action="jumpAdv" data-target="windows">ver todos los ajustes de Windows</button> o ' +
      '<button class="link" data-action="jumpAdv" data-target="drivers">revisar controladores</button>.</p>';
    r.next = ['Hacerlo ahora', 'e768'];
  }

  const stageBack = (step === 1 && c.usbStage !== 'os') || (step === 2 && c.backupStage !== 'pick');
  const footer = '<footer class="wiz-foot">' +
    (stageBack ? '<button class="button ghost" data-action="easyBack">' + icon('e76b') + 'Atrás</button>'
      : step > 1 ? '<button class="button ghost" data-action="easyStep" data-step="' + (step - 1) + '">' + icon('e76b') + 'Atrás</button>' : '<span></span>') +
    '<span class="wiz-count">Paso ' + step + ' de 5</span>' +
    '<div class="actions">' + (r.skip || '') +
    '<button class="button primary wiz-next" data-action="easyNext"' + (state.busy || r.disabled ? ' disabled' : '') + '>' + h(r.next[0]) + icon(r.next[1]) + '</button></div></footer>';

  return '<div class="wizard">' + banner + progress +
    '<section class="wiz-card" data-step="' + step + '"><span class="wiz-kicker">Paso ' + step + ' · ' + h(stepNames[step - 1]) + '</span>' +
    '<h1>' + h(r.title) + '</h1><p class="wiz-lead">' + h(r.lead) + '</p>' + r.content + '</section>' + footer + '</div>';
}

function home() {
  const hardware = state.hardware;
  const dataCount = state.local?.backup.filter(target => target.present).length;
  const installed = state.versions ? Object.values(state.versions).filter(entry => entry.installed).length : null;
  const updatable = state.versions ? Object.values(state.versions).filter(hasUpdate).length : 0;
  const driverTotal = (state.asus || state.updates) ? ((state.asus?.length || 0) + (state.updates?.length || 0)) : null;

  const stats = [
    ['eda2', hardware?.volumes.length ?? '—', 'Unidades detectadas', 'folders', 'info'],
    ['e8b7', dataCount ?? '—', 'Rutas con datos', 'backup', ''],
    ['e71d', installed ?? '—', updatable ? installed + ' instalados · ' + updatable + ' act.' : 'Programas instalados', 'apps', 'good'],
    ['e772', driverTotal ?? '—', 'Controladores hallados', 'drivers', driverTotal ? 'warn' : '']
  ];

  const summary = (label, values) => '<div><dt>' + label + '</dt><dd>' + (values.length
    ? values.map(([value, asset]) => '<span class="hardware-item">' + (asset ? identityMark(asset) : '') + h(value) + '</span>').join('')
    : '—') + '</dd></div>';

  const shortcut = (name, desc, target, tab = '', badge = '') =>
    '<button class="menu-row" data-page="' + target + '"' + (tab ? attrs({tab}) : '') + '>' +
    '<span class="menu-row-icon">' + icon(pages[target][1]) + '</span>' +
    '<span><strong>' + h(name) + '</strong><small>' + h(desc) + '</small></span>' +
    '<span class="actions">' + badge + '<span class="menu-chevron">' + arrow + '</span></span></button>';

  return '<section class="hero"><div class="hero-copy">' +
    '<h1>LapiFormateo</h1>' +
    '<div class="actions">' +
    go('Crear respaldo', 'backup', 'primary', 'e8b7') + go('Restaurar respaldo', 'restore', 'secondary', 'e777') + go('USB booteable', 'usb', 'secondary', 'e88e') +
    '</div></div><div class="hero-machine"><small><span class="signal ' + (hardware ? '' : 'pending') + '"></span> ' +
    (hardware ? 'Inventario del equipo' : state.errors.hardware ? 'Inventario no disponible' : 'Leyendo el equipo') + '</small><h2 class="hardware-heading">' +
    (hardware ? identityMark(vendorIcon(hardware.manufacturer + ' ' + hardware.board), 'e772') : '') +
    h(hardware?.board || (state.errors.hardware ? 'Detección incompleta' : 'Buscando la placa base…')) + '</h2><dl class="machine-specs">' +
    summary('Sistema', hardware ? [[hardware.os + ' · ' + hardware.build, vendorIcon(hardware.os)]] : []) +
    summary('CPU', hardware?.cpu ? [[hardware.cpu, vendorIcon(hardware.cpu)]] : []) +
    summary('GPU', hardware?.gpus?.map(name => [name, vendorIcon(name)]) || []) +
    summary('Memoria', hardware?.memory ? [[gb(hardware.memory)]] : []) +
    '</dl></div></section>' +
    '<div class="tile-grid">' + stats.map(([glyph, amount, label, page, tone]) =>
      '<button class="stat" data-page="' + page + '"><span class="stat-icon ' + tone + '">' + icon(glyph) + '</span><span><strong>' +
      h(amount) + '</strong><small>' + h(label) + '</small></span><span class="stat-arrow">' + arrow + '</span></button>').join('') +
    '</div>' +
    (hardware?.volumes?.length ? '<section class="stack"><div class="section-title"><div><span class="section-kicker">Almacenamiento</span><h2>Unidades detectadas</h2></div>' +
      go('Carpetas de usuario', 'folders', 'ghost compact', 'e8b7') + '</div>' + diskCards(hardware.volumes) + '</section>' : '') +
    '<div class="split-grid"><section class="panel"><div class="section-title"><div><span class="section-kicker">Paso 1</span><h2>Antes de formatear</h2></div></div>' +
    shortcut('Crear respaldo local', dataCount != null ? dataCount + ' rutas con datos detectadas listas para guardar.' : 'Guardá chats, navegadores y configuraciones.', 'backup', '', dataCount ? status(dataCount + ' rutas', 'good') : '') +
    shortcut('USB booteable (Windows / Linux)', 'Prepará un USB con Windows 11 debloateado o grabá ISOs de Ubuntu, Mint, CachyOS, Batocera, Recalbox y más.', 'usb', '', status('Nuevo', 'accent')) +
    shortcut('Controladores sin conexión', 'Exportá el almacén de drivers instalado con PnPUtil.', 'drivers', 'offline') +
    shortcut('Copias detectadas', hardware?.recent ? 'Hay un respaldo reciente disponible para verificar.' : 'Buscá o verificá un respaldo existente.', 'restore', '', hardware?.recent ? status('Disponible', 'good') : '') +
    '</section><section class="panel"><div class="section-title"><div><span class="section-kicker">Paso 2</span><h2>Después de formatear</h2></div></div>' +
    shortcut('Controladores', state.updates ? state.updates.length + ' coincidencias de Windows Update' + (state.asus?.length ? ' · ' + state.asus.length + ' de ASUS' : '') : 'Windows Update y soporte de la placa.', 'drivers', '', driverTotal ? status(String(driverTotal), 'accent') : '') +
    shortcut('Programas', 'Descargá o instalá versiones estables desde WinGet y GitHub.', 'apps', '', updatable ? status(updatable + ' act.', 'info') : '') +
    shortcut('Ajustar y debloatear Windows', 'Quitá telemetría, Copilot, Recall, bloatware y optimizá el rendimiento.', 'windows') + '</section></div>';
}

function backup() {
  const allItems = state.local?.backup || [];
  const baseVisible = allItems.filter(item => state.showMissing || item.present);
  const groups = ['all', ...new Set(baseVisible.map(i => i.group))];
  if (!groups.includes(state.backupGroup)) state.backupGroup = 'all';

  const groupChips = groups.map(g => [
    g,
    g === 'all' ? 'Todos' : g,
    g === 'all' ? baseVisible.length : baseVisible.filter(i => i.group === g).length
  ]);

  const query = state.backupFilter.toLowerCase();
  const rows = baseVisible.filter(item =>
    (state.backupGroup === 'all' || item.group === state.backupGroup) &&
    [item.label, item.group, item.path].join(' ').toLowerCase().includes(query)
  ).map(item => {
    const locPill = !item.present
      ? status('Sin datos', '')
      : item.running.length
        ? status('En uso (' + item.running.join(', ') + ')', 'warn')
        : (!item.onSystemDrive && item.drive)
          ? status('A salvo en ' + item.drive, 'info')
          : (item.group === 'Archivos personales')
            ? status('En ' + (item.drive || 'C:\\') + ' (se formatea)', 'warn')
            : status('Detectada', 'good');
    return row('backup', item.id, item.label, [
      rowLabel(item.label, item.group, identityMark(backupIcons[item.id], item.custom ? 'e8a5' : 'e8b7')),
      pathText(item.path),
      locPill
    ], !item.present);
  });

  const detectedCount = allItems.filter(i => i.present).length;
  return heading('Crear respaldo', 'Revisá dónde están tus carpetas actuales, elegí el disco destino y marcá exactamente qué querés guardar.',
    state.local ? status(detectedCount + ' rutas detectadas', 'good') : '') +
    folderDiagnosisCard(false) +
    pathButton(state.backupPath && state.backupPath === state.hardware?.suggestedBackup ? 'Destino sugerido · disco separado' : 'Destino del respaldo', 'backupPath', state.backupPath, 'eda2') +
    '<div class="layout-row"><div class="actions">' +
    '<span class="sub">¿Qué querés guardar?:</span>' +
    '<span class="preset-pair">' + button('Todo lo de C:\\', 'presetBackup', 'secondary compact', 'e73e', {preset: 'safe'}) + helpBtn('backup:preset-safe', 'Todo lo de C:\\') + '</span>' +
    button('Esencial (Navegadores + IA)', 'presetBackup', 'secondary compact', 'e774', {preset: 'essential'}) +
    button('Gaming y Periféricos', 'presetBackup', 'secondary compact', 'e7fc', {preset: 'gaming'}) +
    button('Desarrollo y SSH', 'presetBackup', 'secondary compact', 'e943', {preset: 'dev'}) +
    button('Carpetas personales en C:\\', 'presetBackup', 'secondary compact', 'e8b7', {preset: 'userC'}) +
    '</div></div>' +
    '<div class="layout-row"><div class="actions">' + search('backup-filter', state.backupFilter, 'Buscar datos o aplicaciones') +
    '<label class="label-check"><input id="show-missing" type="checkbox"' + (state.showMissing ? ' checked' : '') + '> Ver rutas sin datos ' + helpBtn('backup:show-missing', 'Ver rutas sin datos') + '</label></div><div class="actions">' +
    button('Agregar carpeta', 'add', 'secondary', 'e710', {directory: 'true'}) + button('Agregar archivo', 'add', 'secondary', 'e8a5') + '</div></div>' +
    (groups.length > 2 ? chips(groupChips, state.backupGroup, 'backupGroup') : '') +
    table('Elementos para respaldar', ['Elemento', 'Ruta detectada', 'Estado'], rows,
      state.local ? 'No hay coincidencias con este filtro.' : (state.errors.local || 'Buscando rutas locales…'), 'backup', !state.local && !state.errors.local) +
    bar('backup', jobButton('Crear respaldo', 'backup', 'primary', 'e8b7', 'backup', Boolean(state.backupPath)));
}

function restore() {
  const snap = state.snapshot;
  const rows = (snap?.targets || []).map(item =>
    row('restore', item.id, item.label, [rowLabel(item.label, item.group, identityMark(backupIcons[item.id])), h(number.format(item.count)),
      '<div class="stack">' + (item.path ? pathText(item.path) : '<span class="pill warn">Elegí el destino</span>') + '</div>',
      button('Cambiar', 'restorePath', 'ghost compact', 'e8b7', {id: item.id})]));
  const snapBadges = snap
    ? status(number.format(snap.files) + ' archivos', 'good') +
      status(snap.targets.length + ' elementos', 'accent') +
      (snap.created ? status(dateFormat.format(new Date(snap.created)), '') : '') +
      (snap.issues ? status(snap.issues + ' incidencias al copiar', 'warn') : '')
    : '';
  return heading('Restaurar respaldo', 'Verificá la integridad SHA-256 de la copia y revisá las rutas antes de restaurar en este equipo.', snapBadges) +
    '<div class="layout-row"><div class="actions">' + button('Abrir respaldo', 'openSnapshot', 'primary', 'e8e5') +
    (state.hardware?.recent && !snap ? button('Abrir copia detectada', 'recent', 'secondary', 'e81c') : '') + '</div></div>' +
    (snap ? '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon('e777') + '</span><div><strong>Carpeta del respaldo abierto</strong><div>' + pathText(snap.root) + '</div></div></div></div>' : '') +
    table('Elementos para restaurar', ['Elemento', 'Archivos', 'Destino', 'Acción'], rows,
      snap ? 'El respaldo no contiene elementos recuperables.' : 'No hay un respaldo abierto. Usá «Abrir respaldo» para cargar un respaldo.json.', 'restore') +
    (snap ? '<label class="label-check"><input id="replace" type="checkbox"' + (state.replace ? ' checked' : '') +
      '> Reemplazar archivos distintos y guardar una copia anterior (.bak) ' + helpBtn('restore:replace', 'Reemplazar archivos distintos') + '</label>' : '') +
    (snap ? bar('restore', button('Verificar respaldo', 'verify', 'secondary', 'e73e', {job: 'true'}, state.busy) +
      jobButton('Restaurar selección', 'restore', 'primary', 'e777', 'restore')) : '');
}

function folders() {
  const disks = state.hardware?.volumes || [];
  const rows = (state.local?.folders || []).map(item => row('folders', item.key, item.label,
    [rowLabel(item.label, '', identityMark(item.cloud ? 'onedrive' : null)), pathText(item.current), item.cloud ? status('Administrada por OneDrive', 'warn') :
      (state.folderPath ? pathText(state.folderPath.replace(/\\$/, '') + '\\' + item.subfolder) : '<span class="sub">Elegí una carpeta base</span>')], item.cloud));
  return heading('Carpetas de usuario', 'Reubicá las carpetas conocidas de Windows a otra unidad fija. Se comprueba la copia y se conservan los originales.') +
    pathButton('Carpeta base en otra unidad', 'folderPath', state.folderPath, 'eda2') +
    diskCards(disks) +
    table('Carpetas conocidas de Windows', ['Carpeta', 'Ubicación actual', 'Nueva ubicación'], rows, 'Buscando carpetas de usuario…', 'folders', !state.local && !state.errors.local) +
    bar('folders', jobButton('Revertir ubicaciones', 'undoFolders', 'secondary', 'e7a7', 'folders') +
      jobButton('Cambiar ubicaciones', 'move', 'primary', 'e8b7', 'folders', Boolean(state.folderPath)));
}

function segmented(data, current, action, counts = {}) {
  return '<div role="group" aria-label="Vistas" class="segmented">' + Object.entries(data).map(([id, label]) =>
    '<button class="button" data-action="' + action + '"' + attrs({id}) + ' aria-pressed="' + String(id === current) + '">' + h(label) +
    (counts[id] != null ? '<span class="tab-count">' + counts[id] + '</span>' : '') + '</button>').join('') + '</div>';
}

const driverTab = {asus: 0, updates: 1, offline: 2};
function drivers() {
  const admin = Boolean(state.local?.admin);
  const current = state.tab;
  const adminBanner = !admin && current !== 'asus'
    ? '<div class="callout"><div class="callout-copy">' + icon('e72e') +
      '<span>Esta sección requiere permisos de administrador para instalar o exportar controladores.</span></div>' +
      button('Abrir como administrador', 'elevate', 'primary compact', 'e72e', {}, state.busy) + '</div>'
    : '';
  let contents;
  if (current === 'asus') {
    const rows = (state.asus || []).map(item => {
      const glyph = driverGlyph(item.category + ' ' + item.name);
      return row('asus', item.id, item.name, [
        rowLabel(item.name, item.category + ' · ' + item.version, identityMark(vendorIcon(item.name) || 'asus', glyph, glyph)),
        '<span class="nowrap">' + h(item.date) + '</span>', status(item.match, /detectado/.test(item.match) ? 'good' : '')
      ]);
    });
    contents = '<div class="layout-row"><span class="identity sub">' + identityMark(vendorIcon(state.hardware?.manufacturer + ' ' + state.hardware?.board) || 'asus', 'e772') +
      '<strong>' + h(state.hardware?.board || 'Detectando la placa…') + '</strong></span>' +
      button('Soporte ASUS', 'open', 'secondary', 'e8a7', {link: 'asus'}) + '</div>' +
      table('Controladores ASUS', ['Paquete de ASUS', 'Publicación', 'Coincidencia'], rows,
        state.errors.asus || (state.asus ? 'El catálogo integrado está disponible para la ASUS TUF GAMING X870-PLUS WIFI con Windows 11 x64.' : 'Buscando paquetes del fabricante…'),
        'asus', state.asus === null && !state.errors.asus) +
      bar('asus', jobButton('Descargar ZIP', 'downloadAsus', 'primary', 'e896', 'asus'));
  } else if (current === 'updates') {
    const rows = (state.updates || []).map(item => {
      const glyph = driverGlyph(item.class + ' ' + item.name);
      return row('updates', item.id, item.name, [
        rowLabel(item.name, [item.class, item.hardwareId].filter(Boolean).join(' · '),
          identityMark(vendorIcon(item.provider) || vendorIcon(item.name), glyph, glyph)),
        h(item.provider), status(item.downloaded ? 'En caché' : 'Compatible', 'good')
      ]);
    });
    contents = adminBanner + '<div class="layout-row"><span class="sub">Coincidencias exactas por hardware desde Windows Update</span><div class="actions">' +
      button('Windows Update', 'open', 'secondary', 'e8a7', {link: 'windowsUpdate'}) + '</div></div>' +
      table('Controladores de Windows Update', ['Actualización', 'Proveedor', 'Estado'], rows, state.errors.updates ||
        (state.updates ? 'Windows Update no ofrece controladores pendientes.' : 'Windows Update está buscando coincidencias…'),
        'updates', state.updates === null && !state.errors.updates) +
      bar('updates', jobButton('Descargar a caché', 'downloadUpdate', 'secondary', 'e896', 'updates', admin) +
        jobButton('Instalar selección', 'installUpdate', 'primary', 'e73e', 'updates', admin));
  } else {
    contents = adminBanner + '<div class="split-grid"><section class="panel feature-card"><div class="feature-card-head">' +
      '<span class="feature-card-icon">' + icon('e896') + '</span><div class="stack"><h2 class="title-with-help">Exportar controladores (opcional) ' + helpBtn('drivers:offline-export', 'Exportar controladores .inf') + '</h2>' +
      '<p class="sub">Opcional: guardá copias .inf de los drivers ya instalados con PnPUtil. Si tenés internet, después de formatear suele convenir instalar drivers nuevos desde el fabricante o Windows Update.</p></div></div><div class="actions">' +
      button('Exportar drivers', 'exportDrivers', 'primary', 'e896', {job: 'true'}, !admin || state.busy) +
      '</div></section><section class="panel feature-card"><div class="feature-card-head">' +
      '<span class="feature-card-icon">' + icon('e8b7') + '</span><div class="stack"><h2>Recuperar controladores</h2>' +
      '<p class="sub">Seleccioná una carpeta con archivos INF exportados. Windows verifica las firmas y aplica los que coincidan con tus dispositivos.</p></div></div><div class="actions">' +
      button('Instalar desde carpeta', 'importDrivers', 'secondary', 'e8b7', {job: 'true'}, !admin || state.busy) + '</div></section></div>';
  }
  return heading('Controladores', 'Revisá las coincidencias del fabricante y de Windows Update, o prepará una copia sin conexión.') +
    segmented({asus: 'Catálogo ASUS', updates: 'Windows Update', offline: 'Sin conexión'}, current, 'tab', {
      asus: state.asus?.length ?? null,
      updates: state.updates?.length ?? null
    }) + contents;
}

function apps() {
  const catalog = state.local?.apps || [];
  const runtimes = state.local?.runtimes || [];
  const installedList = state.installedApps || [];
  const installedCount = state.versions ? catalog.filter(i => state.versions[i.id]?.installed).length : 0;
  const updateCount = state.versions ? catalog.filter(i => hasUpdate(state.versions[i.id])).length : 0;

  const tabs = segmented({
    catalog: 'Catálogo',
    runtimes: 'Librerías y Runtimes',
    uninstaller: 'Desinstalador y Cleaner'
  }, state.appsTab, 'appsTab', {
    catalog: catalog.length || null,
    runtimes: runtimes.length || null,
    uninstaller: state.installedApps ? installedList.length : null
  });

  const badges = (state.versions ? status(installedCount + ' instalados', 'good') : '') +
    (updateCount ? status(updateCount + ' actualizaciones', 'info') : '') +
    (state.errors.versions ? status('Versiones no disponibles', 'warn') : '');

  let content;
  if (state.appsTab === 'catalog') {
    const groupChips = [
      ['all', 'Todos', catalog.length],
      ...(state.versions ? [['installed', 'Instalados', installedCount]] : []),
      ...(updateCount ? [['updates', 'Con actualización', updateCount]] : []),
      ...[...new Set(catalog.map(i => i.group))].map(g => [g, g, catalog.filter(i => i.group === g).length])
    ];

    const query = state.appFilter.toLowerCase();
    const rows = catalog.filter(item => {
      const version = state.versions?.[item.id];
      const matchGroup = state.appGroup === 'all' ? true
        : state.appGroup === 'installed' ? Boolean(version?.installed)
        : state.appGroup === 'updates' ? hasUpdate(version)
        : item.group === state.appGroup;
      return matchGroup && (item.name + ' ' + item.group + ' ' + item.id + ' ' + (item.description || '')).toLowerCase().includes(query);
    }).map(item => {
      const version = state.versions?.[item.id];
      const updatable = hasUpdate(version);
      const channelTone = item.portable ? 'accent' : (item.source === 'GitHub' || item.source === 'FormAI') ? 'info' : '';
      const channelLabel = item.source === 'FormAI'
        ? (item.portable ? 'FormAI · portable' : 'FormAI · SHA-256')
        : item.portable ? 'GitHub · portable'
        : item.source === 'Official' ? 'Sitio oficial'
        : item.source === 'Store' ? 'Microsoft Store'
        : item.source;
      const caption = item.description ? (item.group + ' · ' + item.description) : item.group;
      return row('apps', item.id, item.name, [
        rowLabel(item.name, caption, identityMark(programs[item.id], item.source === 'FormAI' ? 'e943' : 'e71d')),
        status(channelLabel, channelTone),
        version?.installed ? status(version.installed, updatable ? 'warn' : 'good') : '<span class="sub">' + (state.versions ? 'Sin detectar' : '…') + '</span>',
        '<div class="actions">' + (updatable ? status(version.latest, 'info') : '<span>' + h(version?.latest || (item.source === 'Official' || item.source === 'Store' ? 'Canal estable' : state.versions ? '—' : '…')) + '</span>') + '</div>',
        button('Sitio', 'open', 'ghost compact', 'e8a7', {link: 'vendor', id: item.id})
      ]);
    });

    content = '<div class="layout-row">' + search('app-filter', state.appFilter, 'Buscar programas') + '<div class="actions">' +
      (state.local && !state.local.winget ? button('Obtener App Installer', 'open', 'secondary', 'e719', {link: 'appInstaller'}) : '') +
      button('Instaladores', state.downloads ? 'openPath' : 'open', 'secondary', 'e8b7', state.downloads ? {path: state.downloads} : {link: 'installers'}) +
      button('Portables', 'open', 'secondary', 'e8b7', {link: 'portable'}) + '</div></div>' +
      (catalog.length ? chips(groupChips, state.appGroup, 'appGroup') : '') +
      table('Catálogo de programas', ['Programa', 'Canal', 'Instalada', 'Disponible', 'Origen'], rows,
        state.local ? 'No hay programas que coincidan.' : (state.errors.local || 'Cargando catálogo…'), 'apps', !state.local && !state.errors.local) +
      bar('apps', jobButton('Descargar', 'downloadApps', 'secondary', 'e896', 'apps') +
        jobButton('Instalar o actualizar', 'installApps', 'primary', 'e73e', 'apps'));
  } else if (state.appsTab === 'runtimes') {
    const admin = Boolean(state.local?.admin);
    const groups = [...new Set(runtimes.map(r => r.group))];
    const rtIcons = {
      'DirectX y juegos': ['e7fc', 'warn'],
      'Visual C++ (64 bits)': ['e943', 'info'],
      'Visual C++ (32 bits)': ['e943', ''],
      '.NET Runtime': ['e756', 'good']
    };
    const cardsHtml = !state.local && !state.errors.local ? skeleton(4) : groups.map(grp => {
      const items = runtimes.filter(r => r.group === grp);
      const [glyph, tone] = rtIcons[grp] || ['e943', ''];
      return '<section class="tweak-section"><div class="tweak-section-head">' + icon(glyph) +
        '<h3>' + h(grp) + '</h3>' + status(items.length + ' paquetes', '') +
        '</div><div class="tweak-grid">' + items.map(item =>
          '<label class="tweak-card"><span class="tweak-icon ' + tone + '">' + icon(glyph) + '</span>' +
          '<span class="tweak-body"><span class="tweak-title-row"><strong>' + h(item.name) + '</strong>' + helpBtn('runtime:' + item.id, item.name, item.name, item.description) + '</span><small>' + h(item.description) + '</small>' +
          '<span class="tweak-meta">' + status(item.id, '') + (item.gamingPack ? status('Pack Gaming', 'accent') : '') + '</span></span>' +
          '<span class="tweak-check">' + pick('runtimes', item.id, item.name) + '</span></label>'
        ).join('') + '</div></section>';
    }).join('');

    content = '<div class="layout-row"><div class="actions">' +
      '<span class="sub">Selección rápida:</span>' +
      '<span class="preset-pair">' + button('Pack Gaming completo', 'presetRuntimes', 'secondary compact', 'e7fc', {preset: 'gaming'}) + helpBtn('apps:preset-gaming', 'Pack Gaming completo') + '</span>' +
      button('Todos los Visual C++', 'presetRuntimes', 'secondary compact', 'e943', {preset: 'vc'}) +
      button('Todos los .NET', 'presetRuntimes', 'secondary compact', 'e756', {preset: 'dotnet'}) +
      '</div><div class="actions">' +
      '<span class="preset-pair">' + button('Habilitar .NET Framework 3.5', 'enableNetFx3', 'secondary compact', 'e72e', {}, !admin || state.busy) + helpBtn('apps:netfx3', '.NET Framework 3.5') + '</span>' +
      '</div></div>' +
      cardsHtml +
      bar('runtimes', jobButton('Instalar librerías seleccionadas', 'installRuntimes', 'primary', 'e896', 'runtimes'));
  } else {
    const q = state.installedFilter.toLowerCase();
    const filtered = installedList.filter(a => (a.name + ' ' + a.publisher + ' ' + a.version).toLowerCase().includes(q));
    const rowsHtml = filtered.length
      ? '<div class="table-shell"><table aria-label="Programas instalados"><thead><tr><th scope="col">Programa</th><th scope="col">Editor</th><th scope="col">Versión</th><th scope="col">Instalado</th><th scope="col">Acción</th></tr></thead><tbody>' +
        filtered.map(a => '<tr><td>' + rowLabel(a.name) + '</td><td><span class="sub">' + h(a.publisher || '—') + '</span></td>' +
          '<td>' + (a.version ? status(a.version) : '<span class="sub">—</span>') + '</td>' +
          '<td><span class="sub nowrap">' + h(a.installDate || '—') + '</span></td>' +
          '<td>' + button('Desinstalar', 'uninstallApp', 'danger compact', 'e74d', {id: a.id}, state.busy) + '</td></tr>').join('') +
        '</tbody></table></div>'
      : (state.installedApps === null ? skeleton(5) : empty('No hay programas que coincidan con la búsqueda.'));

    content = '<div class="layout-row">' + search('installed-filter', state.installedFilter, 'Buscar programa instalado') +
      '<div class="actions">' +
      button('Actualizar lista', 'refreshInstalled', 'secondary', 'e72c', {}, state.busy) +
      '<span class="preset-pair">' + button('Limpiar temporales y shaders', 'cleanTemp', 'primary', 'e74d', {}, state.busy) + helpBtn('apps:cleanTemp', 'Limpiar temporales y shaders') + '</span>' +
      '</div></div>' + rowsHtml;
  }

  return heading('Programas y librerías', 'Instalá programas del catálogo, redistributables para juegos (DirectX, Visual C++, .NET) o desinstalá y limpiá temporales.', badges) +
    tabs + content;
}

function usb() {
  const admin = Boolean(state.local?.admin);
  const drives = state.usbDrives || [];
  const winList = state.local?.windowsVersions || [];
  const distros = state.local?.linuxDistros || [];
  const tabs = segmented({windows: 'Windows (95 → 11) + Debloat', linux: 'Linux y Retro Gaming'}, state.usbTab, 'usbTab', {
    windows: winList.length || null,
    linux: distros.length || null
  });

  const usbList = drives.length
    ? '<div class="stack">' + drives.map(d => {
        const selected = state.usbDisk === d.number;
        const letters = d.letters?.length ? d.letters.join(', ') : 'Sin letra';
        return '<button class="usb-card" data-action="selectUsb" data-disk="' + d.number + '" aria-pressed="' + String(selected) + '">' +
          '<div class="identity"><span class="identity-icon">' + icon('e88e') + '</span><div class="row-main">' +
          h(d.friendlyName || ('Disco USB #' + d.number)) + '<small class="sub">Disco #' + d.number + ' · ' + h(letters) + ' · Bus USB extraíble</small></div></div>' +
          '<div class="actions">' + status(gb(d.size), d.size >= 4 * 1073741824 ? 'good' : 'warn') +
          (selected ? status('Seleccionado', 'accent') : '') + '</div></button>';
      }).join('') + '</div>'
    : empty(state.usbDrives ? 'No se detectaron pendrives USB conectados. Conectá uno y tocá «Actualizar USB».' : 'Buscando unidades USB…', true, 'e88e');

  let content;
  if (state.usbTab === 'windows') {
    const iso = state.iso;
    const u = state.unattend;
    const opt = (key, glyph, title, desc) =>
      '<label class="option-card"><span class="option-icon">' + icon(glyph) + '</span>' +
      '<span class="option-body"><span class="option-head"><strong>' + h(title) + '</strong>' + helpBtn('unattend:' + key, title, title, desc) + '</span><small>' + h(desc) + '</small></span>' +
      '<input type="checkbox" data-unattend="' + key + '"' + (u[key] ? ' checked' : '') + '></label>';

    const winCards = '<div class="os-grid">' + winList.map(w => {
      const tone = w.supportsUnattend ? 'good' : w.era === 'Retro' ? 'warn' : 'info';
      return '<div class="os-card"><div class="os-card-top"><span class="os-badge">' + (osIcon(w.id) || icon('e770')) + '</span>' +
        '<div class="os-card-title"><strong>' + h(w.name) + '</strong><small>' + h(w.description) + '</small></div></div>' +
        '<div class="os-card-foot">' + status(w.tag, tone) +
        button('Obtener ISO', 'openWinIso', 'secondary compact', 'e8a7', {id: w.id}) + '</div></div>';
    }).join('') + '</div>';

    const isoCard = iso
      ? '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon('e958') + '</span><div><strong>' + h(iso.name) + '</strong><div>' +
        pathText(iso.path) + '</div><div class="actions">' +
        status(gb(iso.size), 'accent') +
        status(iso.imageFile + ' · ' + gb(iso.imageSize), iso.needsSplit ? 'warn' : 'good') +
        (iso.needsSplit ? status('Split automático UEFI/FAT32', 'info') : status('UEFI + Secure Boot', 'good')) +
        (iso.editions?.length ? status(iso.editions.length + (iso.editions.length === 1 ? ' edición' : ' ediciones'), '') : '') +
        '</div></div></div>' + button('Cambiar ISO', 'chooseIso', 'secondary compact', 'e8e5', {}, state.busy) + '</div>'
      : '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon('e958') + '</span><div><strong>Seleccioná tu archivo .iso de Windows</strong><div class="sub">Cargá la ISO descargada (Windows 10/11 para Debloat automático, o cualquier versión).</div></div></div>' +
        button('Elegir archivo ISO', 'chooseIso', 'primary compact', 'e8e5', {}, state.busy) + '</div>';

    const canCreate = admin && !state.busy && Boolean(iso) && state.usbDisk != null;

    content = (!admin ? '<div class="callout"><div class="callout-copy">' + icon('e72e') +
        '<span>Formatear un pendrive USB requiere administrador. Exportar <code>autounattend.xml</code> funciona sin permisos elevados.</span></div>' +
        button('Abrir como administrador', 'elevate', 'primary compact', 'e72e', {}, state.busy) + '</div>' : '') +
      '<section class="panel stack"><div class="step-head"><span class="step-badge">1</span><h2>Versiones de Windows y archivo ISO</h2></div>' +
      winCards + isoCard +
      (iso?.editions?.length ? '<div class="sub">Ediciones en la ISO: ' + h(iso.editions.join(' · ')) + '</div>' : '') +
      '</section>' +
      '<section class="panel stack"><div class="step-head"><span class="step-badge">2</span><h2>Personalizar y debloatear (Windows 10 / 11)</h2></div>' +
      '<div class="option-grid">' +
      opt('bypassRequirements', 'e72e', 'Sin requisitos TPM / CPU', 'Omite TPM 2.0, Secure Boot y RAM.') +
      opt('bypassMicrosoftAccount', 'e77b', 'Cuenta local (sin Microsoft)', 'Activa BypassNRO sin conexión.') +
      opt('skipPrivacy', 'e727', 'Saltar privacidad OOBE', 'Desactiva diagnóstico inicial.') +
      opt('disableTelemetry', 'ea18', 'Sin telemetría ni anuncios', 'AllowTelemetry=0 + DiagTrack off.') +
      opt('disableAiBloat', 'e99a', 'Sin Copilot, Recall ni Widgets', 'Quita IA, Bing y Edge en 2.º plano.') +
      opt('removeBloatApps', 'e74d', 'Quitar bloatware al instalar', 'Elimina apps preinstaladas.') +
      opt('gamingPerformance', 'e7fc', 'Perfil Gaming / Rendimiento', 'Máximo rendimiento + Game Mode.') +
      opt('classicExplorer', 'e8b7', 'Explorador clásico', 'Menú Win10 + extensiones visibles.') +
      opt('copyAppToUsb', 'e896', 'Incluir LapiFormateo.exe', 'Copia la app al pendrive USB.') +
      '</div>' +
      '<div class="field-row"><label class="sub title-with-help" for="usb-local-user">Usuario local automático (opcional): ' + helpBtn('unattend:localUser', 'Usuario local automático') + '</label>' +
      '<input type="text" id="usb-local-user" class="text-input" maxlength="20" placeholder="Dejar vacío para elegir al instalar" value="' + h(u.localUser) + '"></div>' +
      '</section>' +
      '<section class="panel stack"><div class="layout-row"><div class="step-head"><span class="step-badge">3</span><h2>Unidad USB destino</h2></div>' +
      button('Actualizar USB', 'refreshUsb', 'secondary compact', 'e72c', {}, state.busy) + '</div>' +
      usbList +
      '<div class="actions end">' +
      button('Exportar autounattend.xml + scripts', 'exportUnattend', 'secondary', 'e8b7', {}, state.busy) +
      button('Crear USB booteable', 'createUsb', 'primary', 'e88e', {}, !canCreate) +
      '</div></section>';
  } else {
    const img = state.linuxImage;
    const canFlash = admin && !state.busy && Boolean(img) && state.usbDisk != null;

    const distroCards = '<div class="os-grid">' + distros.map(d =>
      '<div class="os-card"><div class="os-card-top"><span class="os-badge">' + (osIcon(d.id) || icon(d.category === 'Retro Gaming' ? 'e7fc' : 'e756')) + '</span>' +
      '<div class="os-card-title"><strong>' + h(d.name) + '</strong><small>' + h(d.description) + '</small></div></div>' +
      '<div class="os-card-foot">' + status(d.category, d.category === 'Retro Gaming' ? 'accent' : 'info') +
      button('Descargar', 'open', 'secondary compact', 'e8a7', {link: 'distro', id: d.id}) + '</div></div>'
    ).join('') + '</div>';

    const imgCard = img
      ? '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon('e958') + '</span><div><strong>' + h(img.name) + '</strong><div>' +
        pathText(img.path) + '</div><div class="actions">' +
        status(img.format, 'info') + status(gb(img.size) === '0 GB' ? Math.round(img.size / 1048576) + ' MB' : gb(img.size), 'accent') +
        (img.compressed ? status('Descompresión GZip al vuelo', 'good') : '') +
        '</div></div></div>' + button('Cambiar imagen', 'chooseLinuxImage', 'secondary compact', 'e8e5', {}, state.busy) + '</div>'
      : '<div class="pathbox"><div class="pathbox-info"><span class="pathbox-icon">' + icon('e958') + '</span><div><strong>Imagen Linux, Retro o Windows Legacy (.iso / .img / .img.gz)</strong>' +
        '<div class="sub">Grabación directa en modo DD compatible con Linux, Batocera, Recalbox e ISOs híbridas.</div></div></div>' +
        button('Elegir imagen', 'chooseLinuxImage', 'primary compact', 'e8e5', {}, state.busy) + '</div>';

    content = (!admin ? '<div class="callout"><div class="callout-copy">' + icon('e72e') +
        '<span>Grabar una imagen ISO/IMG en modo directo (DD) sobre un pendrive USB requiere permisos de administrador.</span></div>' +
        button('Abrir como administrador', 'elevate', 'primary compact', 'e72e', {}, state.busy) + '</div>' : '') +
      '<section class="panel stack"><div class="step-head"><span class="step-badge">1</span><h2>Distribuciones Linux y Retro Gaming</h2></div>' +
      distroCards + '</section>' +
      '<section class="panel stack"><div class="step-head"><span class="step-badge">2</span><h2>Imagen descargada (.iso, .img o .img.gz)</h2></div>' +
      imgCard + '</section>' +
      '<section class="panel stack"><div class="layout-row"><div class="step-head"><span class="step-badge">3</span><h2>Unidad USB destino</h2></div>' +
      button('Actualizar USB', 'refreshUsb', 'secondary compact', 'e72c', {}, state.busy) + '</div>' +
      usbList +
      '<div class="actions end">' +
      button('Grabar imagen en USB', 'flashLinuxUsb', 'primary', 'e88e', {}, !canFlash) +
      '</div></section>';
  }

  return heading('USB booteable', 'Prepará pendrives con todas las versiones de Windows (95 a 11), debloat automático, Linux o consolas Retro Gaming.') + tabs + content;
}

const groupMeta = {
  'Telemetría y privacidad': ['e72e', ''],
  'IA y Bloatware': ['e99a', 'warn'],
  'Rendimiento y gaming': ['e7fc', 'info'],
  'Servicios en segundo plano': ['e713', ''],
  'Interfaz y Explorador': ['e8b7', 'good']
};

function windows() {
  const admin = Boolean(state.local?.admin);
  const debloatItems = state.local?.debloat || [];
  const inboxItems = state.local?.inbox || [];
  const tweakItems = state.local?.tweaks || [];
  const activeDebloat = debloatItems.filter(r => r.active).length;
  const installedInbox = state.inbox ? inboxItems.filter(item => state.inbox.some(id => id.toLowerCase() === item.id.toLowerCase())).length : null;
  const activeTweaks = tweakItems.filter(t => t.active).length;

  const tabs = segmented({
    debloat: 'Debloat y rendimiento',
    inbox: 'Aplicaciones opcionales',
    tweaks: 'Preferencias'
  }, state.windowsTab, 'windowsTab', {
    debloat: state.local ? activeDebloat + '/' + debloatItems.length : null,
    inbox: installedInbox,
    tweaks: state.local ? activeTweaks + '/' + tweakItems.length : null
  });

  let content;
  if (state.windowsTab === 'debloat') {
    const groups = ['all', ...new Set(debloatItems.map(i => i.group))];
    if (!groups.includes(state.debloatGroup)) state.debloatGroup = 'all';
    const groupChips = groups.map(g => [
      g, g === 'all' ? 'Todos' : g,
      g === 'all' ? debloatItems.length : debloatItems.filter(i => i.group === g).length
    ]);

    const visibleGroups = state.debloatGroup === 'all' ? groups.slice(1) : [state.debloatGroup];
    const cardsHtml = !state.local && !state.errors.local ? skeleton(4) : visibleGroups.map(grp => {
      const items = debloatItems.filter(i => i.group === grp);
      const [glyph, tone] = groupMeta[grp] || ['e713', ''];
      return '<section class="tweak-section"><div class="tweak-section-head">' + icon(glyph) +
        '<h3>' + h(grp) + '</h3>' + status(items.filter(i => i.active).length + '/' + items.length, '') +
        '</div><div class="tweak-grid">' + items.map(item => {
          const disabled = item.requiresAdmin && !admin;
          return '<label class="tweak-card"><span class="tweak-icon ' + (item.active ? 'good' : tone) + '">' + icon(glyph) + '</span>' +
            '<span class="tweak-body"><span class="tweak-title-row"><strong>' + h(item.label) + '</strong>' + helpBtn('debloat:' + item.id, item.label, item.label, item.description) + '</span><small>' + h(item.description) + '</small>' +
            '<span class="tweak-meta">' + status(item.active ? 'Aplicado' : 'Por defecto', item.active ? 'good' : '') +
            (item.requiresAdmin && !admin ? status('Admin', 'warn') : '') + '</span></span>' +
            '<span class="tweak-check">' + pick('debloat', item.id, item.label, disabled) + '</span></label>';
        }).join('') + '</div></section>';
    }).join('');

    content = (!admin ? '<div class="callout"><div class="callout-copy">' + icon('e72e') +
        '<span>Para desactivar telemetría del sistema, servicios o cambiar energía, abrí como administrador.</span></div>' +
        button('Abrir como administrador', 'elevate', 'primary compact', 'e72e', {}, state.busy) + '</div>' : '') +
      '<div class="layout-row"><div class="actions">' +
      '<span class="sub">Perfiles:</span>' +
      '<span class="preset-pair">' + button('Recomendado', 'presetDebloat', 'secondary compact', 'e73e', {preset: 'recommended'}) + helpBtn('preset:recommended', 'Perfil Recomendado') + '</span>' +
      '<span class="preset-pair">' + button('Gaming', 'presetDebloat', 'secondary compact', 'e7fc', {preset: 'gaming'}) + helpBtn('preset:gaming', 'Perfil Gaming') + '</span>' +
      '<span class="preset-pair">' + button('Privacidad', 'presetDebloat', 'secondary compact', 'e72e', {preset: 'privacy'}) + helpBtn('preset:privacy', 'Perfil Privacidad') + '</span>' +
      '</div><div class="actions">' +
      button('Punto de restauración', 'restorePoint', 'secondary compact', 'e81c', {}, !admin || state.busy) +
      '</div></div>' +
      (groups.length > 2 ? chips(groupChips, state.debloatGroup, 'debloatGroup') : '') +
      cardsHtml +
      bar('debloat', jobButton('Revertir selección', 'revertDebloat', 'secondary', 'e7a7', 'debloat') +
        jobButton('Aplicar debloat', 'applyDebloat', 'primary', 'e73e', 'debloat'));
  } else if (state.windowsTab === 'inbox') {
    const rows = inboxItems.map(item => {
      const installed = state.inbox?.some(id => id.toLowerCase() === item.id.toLowerCase());
      return row('inbox', item.id, item.label, [
        rowLabel(item.label, item.id, identityMark(windowsApps[item.id], 'e71d')),
        status(installed ? 'Instalada' : state.inbox ? 'No instalada' : 'Consultando…', installed ? 'good' : ''),
        button('Microsoft Store', 'open', 'ghost compact', 'e8a7', {link: 'store', id: item.id})
      ], installed === false);
    });
    content = '<div class="layout-row"><span class="sub">' + h(state.errors.inbox || 'Las desinstalaciones se aplican únicamente a tu cuenta de usuario.') + '</span>' +
      button('Aplicaciones de inicio', 'open', 'secondary', 'e7e8', {link: 'startup'}) + '</div>' +
      table('Aplicaciones opcionales', ['Aplicación', 'Estado', 'Recuperación'], rows, state.errors.inbox || 'Buscando aplicaciones opcionales…', 'inbox', !state.local && !state.errors.local) +
      bar('inbox', jobButton('Desinstalar selección', 'removeApps', 'danger', 'e74d', 'inbox'));
  } else {
    const tweakCards = !state.local && !state.errors.local ? skeleton(3) : '<div class="tweak-grid">' + tweakItems.map(item =>
      '<label class="tweak-card"><span class="tweak-icon ' + (item.active ? 'good' : 'info') + '">' + icon('e713') + '</span>' +
      '<span class="tweak-body"><span class="tweak-title-row"><strong>' + h(item.label) + '</strong>' + helpBtn('tweak:' + item.id, item.label, item.label, item.description) + '</span><small>' + h(item.description) + '</small>' +
      '<span class="tweak-meta">' + status(item.active ? 'Activo' : 'Sin aplicar', item.active ? 'good' : '') + '</span></span>' +
      '<span class="tweak-check">' + pick('tweaks', item.id, item.label) + '</span></label>'
    ).join('') + '</div>';
    content = '<div class="layout-row"><span class="sub">Cada ajuste guarda su valor previo para poder revertirlo cuando quieras.</span><div class="actions">' +
      button('Almacenamiento', 'open', 'secondary', 'e7b8', {link: 'storage'}) +
      button('Capturas', 'open', 'secondary', 'e722', {link: 'capture'}) + '</div></div>' +
      tweakCards +
      bar('tweaks', jobButton('Revertir ajustes', 'revertTweaks', 'secondary', 'e7a7', 'tweaks') +
        jobButton('Aplicar ajustes', 'applyTweaks', 'primary', 'e73e', 'tweaks'));
  }
  return heading('Ajustar y debloatear Windows', 'Elegí un perfil rápido o marcá visualmente las optimizaciones de telemetría, IA y rendimiento.') + tabs + content;
}

function formatLogLine(line) {
  const match = line.match(/^(\[\d{2}:\d{2}:\d{2}\])\s*(.*)$/);
  const body = match ? match[2] : line;
  const tone = /error|fall|incidencia|no coincide|inválid|dañad|rechaz|detuvieron/i.test(body) ? 'error'
    : /omitid|conflicto|requiere|sin cambio|pendiente|advertencia/i.test(body) ? 'warn'
    : /verificad|guardado|completad|instalado|exportados|correctos|aplicado|restaurado|lista en/i.test(body) ? 'good' : '';
  return '<span class="log-line ' + tone + '">' +
    (match ? '<span class="log-time">' + h(match[1]) + '</span>' : '') + h(body) + '</span>';
}

function activity() {
  const count = state.logs.length;
  return heading('Actividad', 'Resultados y rutas de las tareas ejecutadas en esta sesión.',
    count ? status(count + (count === 1 ? ' evento' : ' eventos'), 'accent') : '') +
    '<div class="actions">' +
    button('Abrir registros', 'open', 'secondary', 'e8b7', {link: 'logs'}) +
    button('Copiar registro', 'copy', 'secondary', 'e8c8', {}, !count) +
    button('Limpiar vista', 'clearLogs', 'ghost', 'e74d', {}, !count) +
    '</div><div class="console" id="console" tabindex="0" role="log" aria-label="Registro de actividad">' +
    (count ? state.logs.map(formatLogLine).join('') : '<span class="sub">Todavía no hay tareas registradas en esta sesión.</span>') + '</div>';
}

const views = {easy, home, backup, usb, restore, folders, drivers, apps, windows, activity};

function syncHeaderCheckbox(group) {
  const header = main.querySelector('input[data-select-all="' + CSS.escape(group) + '"]');
  if (!header) return;
  const boxes = [...main.querySelectorAll('input[data-group="' + CSS.escape(group) + '"]:not(:disabled)')];
  if (!boxes.length) { header.checked = false; header.indeterminate = false; header.disabled = true; return; }
  const checked = boxes.filter(b => b.checked).length;
  header.disabled = false;
  header.checked = checked === boxes.length;
  header.indeterminate = checked > 0 && checked < boxes.length;
}

function render() {
  const active = document.activeElement;
  const field = active?.id;
  const checkbox = active?.matches('input[data-group]') ? active.dataset : null;
  const control = main.contains(active) && active?.matches('button') ? active.dataset : null;
  const viewKey = state.page + ':' + (state.page === 'easy' ? state.easyStep : state.page === 'drivers' ? state.tab : '');
  const entering = viewKey !== render.lastKey;
  render.lastKey = viewKey;
  main.innerHTML = '<div class="view' + (entering ? ' enter' : '') + '">' + views[state.page]() + '</div>';
  markPage();
  for (const header of main.querySelectorAll('input[data-select-all]')) {
    syncHeaderCheckbox(header.dataset.selectAll);
  }
  const consoleEl = $('console');
  if (consoleEl) consoleEl.scrollTop = consoleEl.scrollHeight;
  let next = field ? $(field) : checkbox ? main.querySelector('[data-group="' + CSS.escape(checkbox.group) + '"][data-id="' + CSS.escape(checkbox.id) + '"]') : null;
  if (!next && control) next = [...main.querySelectorAll('button')].find(btn =>
    Object.entries(control).every(([key, value]) => btn.dataset[key] === value));
  if (next && next !== active) next.focus({preventScroll: true});
}

let transition;
function navigate(page, tab) {
  if (!views[page] || (page === state.page && (!tab || tab === state.tab))) return;
  transition?.skipTransition();
  const swap = () => {
    state.page = page;
    if (tab && page === 'drivers') state.tab = tab;
    render();
    window.scrollTo(0, 0);
    document.querySelector(".shell")?.scrollTo({top: 0, behavior: "instant"});
    main.focus({preventScroll: true});
  };
  if (document.startViewTransition && !matchMedia('(prefers-reduced-motion: reduce)').matches)
    transition = document.startViewTransition(swap);
  else swap();
}

function updateCounts(group) {
  main.querySelectorAll('[data-count="' + group + '"]').forEach(element => {
    const count = sets[group].size;
    element.textContent = count + (count === 1 ? ' seleccionado' : ' seleccionados');
  });
  main.querySelectorAll('[data-requires="' + group + '"]').forEach(element => {
    element.disabled = state.busy || !sets[group].size || element.dataset.available === 'false';
  });
  syncHeaderCheckbox(group);
}

function toast(message, error = false) {
  const item = document.createElement('div');
  item.className = 'toast' + (error ? ' error' : '');
  const body = document.createElement('div');
  body.className = 'toast-body';
  const glyph = document.createElement('span');
  glyph.className = 'fluent';
  glyph.setAttribute('aria-hidden', 'true');
  glyph.innerHTML = error ? '&#xe783;' : '&#xe73e;';
  const text = document.createElement('span');
  text.textContent = message;
  body.append(glyph, text);
  const close = document.createElement('button');
  close.className = 'button ghost compact';
  close.textContent = 'Cerrar';
  close.addEventListener('click', () => item.remove());
  item.append(body, close);
  $('toast-tray').append(item);
  while ($('toast-tray').children.length > 3) $('toast-tray').firstElementChild.remove();
  if (!error) setTimeout(() => item.remove(), 6500);
}

function confirmAction(title, copy, action = 'Confirmar', danger = false) {
  const dialog = $('confirmation');
  $('confirm-title').textContent = title;
  $('confirm-copy').textContent = copy;
  const confirmBtn = $('confirm-action');
  confirmBtn.textContent = action;
  confirmBtn.className = 'button ' + (danger ? 'danger' : 'primary');
  $('confirm-glyph').className = 'dialog-glyph' + (danger ? ' warn' : '');
  dialog.returnValue = 'cancel';
  dialog.showModal();
  return new Promise(resolve => dialog.addEventListener('close', () => resolve(dialog.returnValue === 'ok'), {once: true}));
}

function showHelp(key, fallbackTitle = '', fallbackDesc = '') {
  const info = resolveHelp(key, fallbackTitle, fallbackDesc);
  $('help-title').textContent = info.title;
  $('help-body').innerHTML =
    '<p class="help-summary">' + h(info.summary) + '</p>' +
    (info.points?.length ? '<ul class="help-list">' + info.points.map(p => '<li>' + h(p) + '</li>').join('') + '</ul>' : '') +
    (info.tech ? '<div class="help-tech">' + h(info.tech) + '</div>' : '');
  $('help-dialog').showModal();
}

function chooseArch(name, hasDual) {
  if (!hasDual) return Promise.resolve('');
  const dialog = $('arch-dialog');
  $('arch-title').textContent = '¿Qué versión de ' + name + '?';
  $('arch-copy').textContent = 'Elegí si necesitás la ISO de 64 bits (x64, recomendada para 4 GB de RAM o más) o de 32 bits (x86, para equipos antiguos o software de 32 bits).';
  dialog.returnValue = 'cancel';
  dialog.showModal();
  return new Promise(resolve => dialog.addEventListener('close', () => resolve(dialog.returnValue), {once: true}));
}

async function discover(key, action = key) {
  try {
    const result = await call(action);
    state[key] = result;
    if (key === 'asus' || key === 'updates') {
      const available = new Set(result.map(item => item.id));
      for (const id of sets[key]) if (!available.has(id)) sets[key].delete(id);
    }
    delete state.errors[key];
    return result;
  } catch (error) {
    state.errors[key] = error.message;
    return null;
  } finally { render(); }
}

async function scan() {
  if (state.scan) return;
  state.scan = true;
  markPage();
  $('announcer').textContent = 'Detectando hardware, datos, programas y controladores.';
  const local = discover('local').then(result => {
    if (!result) return;
    if (!state.backupPath && result.folderSummary?.suggestedBackupOnFoldersDrive) {
      state.backupPath = result.folderSummary.suggestedBackupOnFoldersDrive;
      render();
    }
    if (!state.first || result.driverTab == null) return;
    navigate('drivers', ['asus', 'updates', 'offline'][result.driverTab]);
  });
  const session = state.first ? await call('loadSession').catch(() => null) : null;
  if (session) { applySession(session); render(); toast('Abierto como administrador. Tus elecciones siguen ahí.'); }
  const hardware = discover('hardware').then(async result => {
    if (!result) return;
    if (!state.backupPath && result.suggestedBackup) state.backupPath = result.suggestedBackup;
    render();
    if (result.recent && !state.snapshot && !state.claimSnapshot) {
      try {
        const snapshot = await call('loadSnapshot', {path: result.recent});
        if (!state.claimSnapshot) state.snapshot = snapshot;
      } catch (error) { state.logs.push(error.message); }
      render();
    }
  });
  await Promise.all([local, hardware, discover('versions'), discover('inbox'), discover('asus'), discover('updates'), discover('usbDrives'), discover('selfUpdate', 'checkUpdate'), discover('wizard', 'wizardStatus'), discover('firmware'), discover('guide')]);
  if (session) { applySession(session); render(); }
  if (state.first && state.wizard?.formattedDetected && !session) {
    state.mode = 'easy';
    state.page = 'easy';
    state.easyStep = 5;
    if (state.wizard.plan?.folderBase && !state.folderPath) {
      state.folderPath = state.wizard.plan.folderBase;
    }
    if (state.wizard.plan?.backupManifest && !state.snapshot) {
      call('loadSnapshot', {path: state.wizard.plan.backupManifest}).then(s => { if (s) { state.snapshot = s; render(); } }).catch(() => {});
    }
    toast('¡Equipo recién formateado detectado! Seguí los pasos de Post-Formateo.');
    render();
  }
  state.first = false;
  state.scan = false;
  $('announcer').textContent = 'Detección terminada.';
  markPage();
}

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  localStorage.setItem('theme', theme);
  $('theme').innerHTML = icon(theme === 'dark' ? 'e706' : 'e708');
  $('theme').setAttribute('aria-label', theme === 'dark' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro');
  call('theme', {dark: theme === 'dark'}).catch(() => {});
}

function ids(group) { return [...sets[group]]; }
function folder(initial) { return call('chooseFolder', {initial}); }

function report(result, good) {
  if (!result) return;
  toast(result.issues ? result.issues + ' incidencias. Revisá Actividad.' : good, Boolean(result.issues));
}

function runPresetBackup(preset) {
  const items = (state.local?.backup || []).filter(i => i.present);
  sets.backup.clear();
  for (const item of items) {
    const g = item.group;
    const pickItem =
      (preset === 'safe' && item.onSystemDrive) ||
      (preset === 'essential' && ['Navegadores', 'IA local', 'IA y editores', 'Configuraciones', 'Utilidades y sistema'].includes(g)) ||
      (preset === 'gaming' && ['Periféricos y RGB', 'Juegos de ritmo', 'Juegos y emuladores', 'Streaming y diseño', 'Música y audio'].includes(g)) ||
      (preset === 'dev' && ['Desarrollo y credenciales', 'IA y editores', 'Configuraciones'].includes(g)) ||
      (preset === 'userC' && g === 'Archivos personales' && item.onSystemDrive);
    if (pickItem) sets.backup.add(item.id);
  }
}

let isoTimer = null;
function watchIso(on) {
  state.isoWatch = on;
  clearInterval(isoTimer);
  if (!on) return;
  const started = Date.now();
  isoTimer = setInterval(async () => {
    if (Date.now() - started > 3 * 3600e3) return watchIso(false);
    const found = await call('findIso').catch(() => null);
    if (!found || found.path === state.iso?.path) return;
    watchIso(false);
    toast('Encontré la ISO: ' + found.name + '. Revisándola…');
    try { state.iso = await call('inspectIso', {path: found.path}); toast('ISO lista: ' + state.iso.name); }
    catch (e) { toast(e.message, true); }
    render();
  }, 4000);
}

async function easyNext() {
  const c = easyDefaults();
  const goStep = n => runAction('easyStep', {step: n});
  switch (state.easyStep) {
    case 1: {
      if (c.usbStage === 'os') {
        if (c.os === 'have') return goStep(2);
        if (c.os === 'other') return runAction('jumpAdv', {target: 'usb'});
        if (!state.iso) {
          const found = !state.isoWatch && await call('findIso').catch(() => null);
          if (found) {
            toast('Ya tenías una ISO en Descargas: ' + found.name + '. Revisándola…');
            state.iso = await call('inspectIso', {path: found.path});
            return render();
          }
          await call('open', {link: c.os === 'win10' ? 'winver' : 'windows11', id: 'win10'});
          watchIso(true);
          return render();
        }
        c.usbStage = 'custom';
        discover('usbDrives');
        return render();
      }
      if (c.usbStage === 'custom') { c.usbStage = 'drive'; await discover('usbDrives'); return render(); }
      await runAction('createUsb', {});
      if (state.usbCreated) { c.usbStage = 'os'; c.os = 'have'; return goStep(2); }
      return;
    }
    case 2: {
      if (c.backupStage === 'pick') {
        if (c.backup === 'make') { c.backupStage = 'items'; if (!state.backupPath && state.hardware?.suggestedBackup) state.backupPath = state.hardware.suggestedBackup; return render(); }
        return goStep(3);
      }
      const before = state.snapshot;
      await runAction('backup', {});
      if (state.snapshot && state.snapshot !== before) { c.backupStage = 'pick'; c.backup = 'done'; return goStep(3); }
      return;
    }
    case 3:
      if (!(state.planDraft.usbSavedPath || state.wizard?.planPath)) {
        await runAction('savePlanToUsb', {});
        if (!state.planDraft.usbSavedPath) return;
      }
      return goStep(4);
    case 4: return goStep(5);
    default: {
      const admin = Boolean(state.local?.admin);
      const preset = state.wizard?.plan?.debloatPreset || state.planDraft.debloatPreset;
      const appIds = postAppList().map(a => a.id).filter(id => sets.postApps.has(id));
      const restoreTargets = (state.snapshot?.targets || []).filter(t => sets.restore.has(t.id) && t.path);
      const tasks = [];
      if (c.post.has('debloat') && admin && preset !== 'none') tasks.push(['Optimizar Windows', async () => {
        report(await call('debloat', {ids: postRules(preset).map(r => r.id), undo: false}), 'Windows optimizado.');
      }]);
      if (c.post.has('restore') && restoreTargets.length) tasks.push(['Restaurar ' + restoreTargets.length + ' elementos del respaldo', async () => {
        report(await call('restore', {ids: restoreTargets.map(t => t.id), paths: Object.fromEntries(restoreTargets.map(t => [t.id, t.path])), replace: false}), 'Respaldo restaurado.');
      }]);
      if (c.post.has('apps') && appIds.length) tasks.push(['Bajar e instalar ' + appIds.length + ' programas', async () => {
        report(await call('packages', {ids: appIds, path: null, install: true}), 'Programas reinstalados.');
      }]);
      if (c.post.has('runtimes')) tasks.push(['Librerías para juegos', async () => {
        const ids = (state.local?.runtimes || []).filter(r => r.gamingPack).map(r => r.id);
        report(await call('installRuntimes', {ids}), 'Librerías para juegos instaladas.');
      }]);
      if (!tasks.length) return toast('Marcá al menos una tarea.', true);
      if (!await confirmAction('Dejar el Windows listo', 'Vamos a hacer, en este orden:\n• ' + tasks.map(t => t[0]).join('\n• '), 'Empezar')) return;
      for (const [, run] of tasks) await run();
      await discover('local');
      return discover('versions');
    }
  }
}

async function runAction(action, data) {
  switch (action) {
    case 'showHelp': return showHelp(data.key, data.title, data.desc);
    case 'scan': return scan();
    case 'setMode':
      state.mode = data.mode;
      state.returnEasyStep = null;
      state.page = data.mode === 'easy' ? 'easy' : 'home';
      return render();
    case 'easyStep':
      state.mode = 'easy';
      state.returnEasyStep = null;
      state.page = 'easy';
      state.easyStep = Number(data.step);
      return render();
    case 'jumpAdv':
      if (state.mode === 'easy') state.returnEasyStep = state.easyStep;
      state.mode = 'advanced';
      return navigate(data.target, data.tab);
    case 'returnEasy':
      state.mode = 'easy';
      state.page = 'easy';
      if (state.returnEasyStep != null) state.easyStep = state.returnEasyStep;
      state.returnEasyStep = null;
      return render();
    case 'setBiosBrand':
      state.biosBrand = data.brand;
      return render();
    case 'setPlanPreset':
      state.planDraft.debloatPreset = data.preset;
      return render();
    case 'easyChoose':
      if (data.key === 'preset') {
        if (data.value === 'custom' && state.planDraft.debloatPreset !== 'custom') seedCustomFrom(sets.debloat.size ? 'keep' : 'custom');
        state.planDraft.debloatPreset = data.value;
      }
      else if (data.key === 'disk') state.usbDisk = Number(data.value);
      else easyDefaults()[data.key] = data.value;
      return render();
    case 'easyBack': {
      const c = easyDefaults();
      if (state.easyStep === 1) c.usbStage = c.usbStage === 'drive' ? 'custom' : 'os';
      else if (state.easyStep === 2) c.backupStage = 'pick';
      return render();
    }
    case 'easyUnattend':
      state.unattend[data.value] = !state.unattend[data.value];
      return render();
    case 'easyUnattendAll':
      for (const [k] of unattendOptions) state.unattend[k] = data.on === 'true';
      return render();
    case 'easyPick':
      if (data.group === 'debloat' && state.planDraft.debloatPreset !== 'custom') { seedCustomFrom(state.planDraft.debloatPreset); state.planDraft.debloatPreset = 'custom'; }
      if (sets[data.group].has(data.id)) sets[data.group].delete(data.id); else sets[data.group].add(data.id);
      return render();
    case 'easyPickGroup': {
      if (data.group === 'debloat' && state.planDraft.debloatPreset !== 'custom') { seedCustomFrom(state.planDraft.debloatPreset); state.planDraft.debloatPreset = 'custom'; }
      const list = data.group === 'backup'
        ? (state.local?.backup || []).filter(i => i.present && i.group === data.name)
        : data.group === 'debloat' ? (state.local?.debloat || []).filter(x => x.group === data.name)
        : data.group === 'restore' ? (state.snapshot?.targets || []).filter(x => x.group === data.name)
        : data.group === 'postApps' ? postAppList().filter(a => a.group === data.name)
        : (state.local?.apps || []).filter(a => state.versions?.[a.id]?.installed && (a.category || a.group || 'Programas') === data.name);
      for (const it of list) data.on === 'true' ? sets[data.group].add(it.id) : sets[data.group].delete(it.id);
      return render();
    }
    case 'easyBackupPreset':
      if (data.preset === 'none') sets.backup.clear(); else runPresetBackup(data.preset);
      return render();
    case 'easyRefreshUsb':
      await discover('usbDrives');
      return render();
    case 'easyToggle': {
      const set = easyDefaults().post;
      if (set.has(data.value)) set.delete(data.value); else set.add(data.value);
      return render();
    }
    case 'easyNext': return easyNext();
    case 'easyPlanDest': {
      const dest = await folder(state.planDest || undefined);
      if (dest) { state.planDest = dest; state.planDraft.usbSavedPath = ''; }
      return render();
    }
    case 'savePlanToUsb': {
      const dest = state.mode === 'easy' && state.planDest ? state.planDest : await folder();
      if (!dest) return;
      const installedIds = state.versions ? Object.entries(state.versions).filter(([, v]) => v.installed).map(([id]) => id) : [];
      const userFolders = Object.fromEntries((state.local?.folders || []).map(f => [f.key, f.current]));
      const plan = {
        version: 1,
        createdAt: new Date().toISOString(),
        sourceBoard: state.hardware?.board || '',
        sourceOs: state.hardware?.os || '',
        machineGuid: state.wizard?.currentGuid || '',
        backupManifest: state.snapshot ? (state.snapshot.root + '\\respaldo.json') : null,
        driversDir: null,
        debloatPreset: state.planDraft.debloatPreset,
        debloatIds: state.planDraft.debloatPreset === 'custom' ? [...sets.debloat] : [],
        selectedApps: state.easyChoice?.appsSeeded ? installedIds.filter(id => sets.apps.has(id)) : installedIds,
        installGamingRuntimes: state.planDraft.installGamingRuntimes,
        folderBase: state.folderPath || state.local?.folderSummary?.primarySeparateDrive || null,
        userFolders,
        completedPostSteps: []
      };
      const res = await call('savePlanToUsb', {path: dest, copyExe: state.planDraft.copyExe, plan});
      if (res) {
        state.planDraft.usbSavedPath = res.path;
        toast('Plan y LapiFormateo guardados en ' + dest);
        await discover('wizard', 'wizardStatus');
      }
      return render();
    }
    case 'easyRunDebloat': {
      const admin = Boolean(state.local?.admin);
      const idsToRun = (state.local?.debloat || []).filter(r => r.presets?.includes(data.preset) && (!r.requiresAdmin || admin)).map(r => r.id);
      if (!idsToRun.length) throw new Error('Abrí LapiFormateo como administrador para aplicar el perfil completo.');
      if (!await confirmAction('Aplicar perfil ' + data.preset, 'Se aplicarán ' + idsToRun.length + ' optimizaciones seguras y reversibles.', 'Aplicar')) return;
      report(await call('debloat', {ids: idsToRun, undo: false}), 'Perfil de Debloat aplicado.');
      return discover('local');
    }
    case 'easyInstallSavedApps': {
      const saved = state.wizard?.plan?.selectedApps || [];
      if (!saved.length) return;
      if (!await confirmAction('Reinstalar programas guardados', 'Se instalarán ' + saved.length + ' programas registrados antes del formateo vía WinGet.', 'Instalar')) return;
      report(await call('packages', {ids: saved, path: null, install: true}), 'Programas reinstalados.');
      return discover('versions');
    }
    case 'easyInstallRuntimes': {
      const gamingRts = (state.local?.runtimes || []).filter(r => r.gamingPack).map(r => r.id);
      if (!await confirmAction('Instalar Pack Gaming', 'Se instalarán DirectX, XNA, OpenAL, todos los Visual C++ (2005–2022) y .NET 8.', 'Instalar')) return;
      report(await call('installRuntimes', {ids: gamingRts}), 'Pack Gaming instalado correctamente.');
      return render();
    }
    case 'applySelfUpdate': {
      const info = state.selfUpdate;
      if (!info?.available) return;
      if (!await confirmAction('Actualizar LapiFormateo', 'Descargar ' + info.latest + ' desde GitHub Releases y reiniciar la aplicación automáticamente.', 'Actualizar ahora')) return;
      await call('applySelfUpdate', {url: info.url, version: info.latest});
      toast('Actualización descargada. Reiniciando LapiFormateo…');
      return;
    }
    case 'theme': return applyTheme(document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark');
    case 'tab': state.tab = data.id; return render();
    case 'windowsTab': state.windowsTab = data.id; return render();
    case 'usbTab': state.usbTab = data.id; return render();
    case 'appsTab':
      state.appsTab = data.id;
      if (data.id === 'uninstaller' && !state.installedApps) discover('installedApps');
      return render();
    case 'presetRuntimes': {
      sets.runtimes.clear();
      for (const r of (state.local?.runtimes || [])) {
        if ((data.preset === 'gaming' && r.gamingPack) ||
            (data.preset === 'vc' && r.id.includes('VCRedist')) ||
            (data.preset === 'dotnet' && r.id.includes('DotNet')))
          sets.runtimes.add(r.id);
      }
      render();
      toast('Seleccionadas ' + sets.runtimes.size + ' librerías.');
      return;
    }
    case 'installRuntimes': {
      const names = (state.local?.runtimes || []).filter(r => sets.runtimes.has(r.id)).map(r => r.name);
      if (!await confirmAction('Instalar librerías y redistributables', 'Se instalarán vía WinGet oficial:\n\n' + names.join('\n'), 'Instalar')) return;
      report(await call('installRuntimes', {ids: ids('runtimes')}), 'Librerías instaladas correctamente.');
      return render();
    }
    case 'enableNetFx3': {
      if (!await confirmAction('Habilitar .NET Framework 3.5', 'Windows descargará y activará .NET Framework 3.5 (necesario para juegos antiguos) mediante DISM.', 'Habilitar')) return;
      const res = await call('enableNetFx3');
      if (res) toast(res.message || '.NET Framework 3.5 habilitado.');
      return;
    }
    case 'refreshInstalled': return discover('installedApps');
    case 'uninstallApp': {
      const app = (state.installedApps || []).find(a => a.id === data.id);
      if (!app) return;
      if (!await confirmAction('Desinstalar programa', 'Se abrirá el desinstalador oficial de:\n\n' + app.name + (app.version ? ' (' + app.version + ')' : ''), 'Desinstalar', true)) return;
      await call('uninstallApp', {id: app.id});
      toast('Desinstalador de ' + app.name + ' finalizado.');
      return discover('installedApps');
    }
    case 'cleanTemp': {
      if (!await confirmAction('Limpiar temporales y caché de shaders', 'Se eliminarán archivos temporales de %TEMP% y cachés de shaders DirectX/NVIDIA que no estén en uso. No borra archivos personales.', 'Limpiar')) return;
      const res = await call('cleanTemp');
      if (res) toast('Limpieza lista: ' + res.files + ' archivos (' + res.mb + ' MB liberados).');
      return;
    }
    case 'backupGroup': state.backupGroup = data.id; return render();
    case 'useFolderDrive':
      if (data.path) {
        state.backupPath = data.path;
        toast('Destino del respaldo fijado en ' + data.path);
        render();
      }
      return;
    case 'presetBackup': {
      runPresetBackup(data.preset);
      state.backupGroup = 'all';
      render();
      toast('Seleccionadas ' + sets.backup.size + ' rutas para respaldar.');
      return;
    }
    case 'appGroup': state.appGroup = data.id; return render();
    case 'debloatGroup': state.debloatGroup = data.id; return render();
    case 'presetDebloat': {
      const admin = Boolean(state.local?.admin);
      sets.debloat.clear();
      for (const item of (state.local?.debloat || [])) {
        if (item.presets?.includes(data.preset) && (!item.requiresAdmin || admin)) sets.debloat.add(item.id);
      }
      state.debloatGroup = 'all';
      render();
      toast('Perfil seleccionado (' + sets.debloat.size + ' reglas).');
      return;
    }
    case 'restorePoint': {
      if (!await confirmAction('Crear punto de restauración', 'Se creará un punto de restauración del sistema antes de aplicar cambios de debloat.', 'Crear punto')) return;
      await call('restorePoint');
      toast('Punto de restauración creado correctamente.');
      return;
    }
    case 'applyDebloat':
    case 'revertDebloat': {
      const undo = action === 'revertDebloat';
      const names = (state.local?.debloat || []).filter(i => sets.debloat.has(i.id)).map(i => i.label);
      if (!await confirmAction(undo ? 'Revertir debloat' : 'Aplicar debloat y optimización',
        (undo ? 'Se restaurarán los valores previos de:\n\n' : 'Se aplicarán las siguientes optimizaciones:\n\n') + names.join('\n'),
        undo ? 'Revertir' : 'Aplicar')) return;
      report(await call('debloat', {ids: ids('debloat'), undo}), undo ? 'Cambios revertidos.' : 'Debloat aplicado. Reiniciá o cerrá sesión para completar todos los ajustes.');
      return discover('local');
    }
    case 'refreshUsb': {
      await discover('usbDrives');
      if (state.usbDisk != null && !state.usbDrives?.some(d => d.number === state.usbDisk)) state.usbDisk = null;
      return render();
    }
    case 'selectUsb': {
      state.usbDisk = Number(data.disk);
      return render();
    }
    case 'chooseIso': {
      const info = await call('chooseIso');
      if (info) { state.iso = info; toast('ISO cargada: ' + info.name); render(); }
      return;
    }
    case 'exportUnattend': {
      const dest = await folder();
      if (!dest) return;
      const res = await call('exportUnattend', {path: dest, ...state.unattend});
      if (res) toast('autounattend.xml y scripts guardados en ' + res.path);
      return;
    }
    case 'createUsb': {
      const drive = state.usbDrives?.find(d => d.number === state.usbDisk);
      if (!drive || !state.iso) return;
      const msg = 'ATENCIÓN: Se borrarán TODOS los datos del pendrive seleccionado:\n\n' +
        drive.friendlyName + ' (' + gb(drive.size) + ', Disco #' + drive.number + ')\n\n' +
        'ISO: ' + state.iso.name + '\n\nSe creará un USB booteable UEFI con tu configuración de debloat (autounattend.xml).';
      if (!await confirmAction('Formatear y crear USB booteable', msg, 'Borrar USB y crear', true)) return;
      state.usbCreated = false;
      const res = await call('createUsb', {diskNumber: drive.number, isoPath: state.iso.path, ...state.unattend});
      if (res) { state.usbCreated = true; toast('¡USB booteable creado correctamente en ' + res.path + '!'); }
      return discover('usbDrives');
    }
    case 'chooseLinuxImage': {
      const info = await call('chooseLinuxImage');
      if (info) { state.linuxImage = info; toast('Imagen cargada: ' + info.name); render(); }
      return;
    }
    case 'flashLinuxUsb': {
      const drive = state.usbDrives?.find(d => d.number === state.usbDisk);
      if (!drive || !state.linuxImage) return;
      const msg = 'ATENCIÓN: Se borrarán TODOS los datos del pendrive seleccionado:\n\n' +
        drive.friendlyName + ' (' + gb(drive.size) + ', Disco #' + drive.number + ')\n\n' +
        'Imagen: ' + state.linuxImage.name + ' (' + state.linuxImage.format + ')\n\nSe grabará en modo imagen directa (DD).';
      if (!await confirmAction('Grabar imagen en USB', msg, 'Borrar USB y grabar', true)) return;
      const res = await call('flashLinuxUsb', {diskNumber: drive.number, imagePath: state.linuxImage.path});
      if (res) toast('¡Imagen grabada correctamente en ' + res.drive + '!');
      return discover('usbDrives');
    }
    case 'clearSearch':
      if (data.field === 'backup-filter') state.backupFilter = '';
      if (data.field === 'app-filter') state.appFilter = '';
      if (data.field === 'installed-filter') state.installedFilter = '';
      render();
      $(data.field)?.focus();
      return;
    case 'clearLogs':
      state.logs = [];
      return render();
    case 'cancel': return call('cancel');
    case 'open': return call('open', {link: data.link, id: data.id});
    case 'openWinIso': {
      const win = (state.local?.windowsVersions || []).find(w => w.id === data.id);
      if (!win) return;
      const dual = (win.architectures?.length || 0) > 1 && !win.supportsUnattend;
      const arch = await chooseArch(win.name, dual);
      if (arch === 'cancel') return;
      return call('open', {link: 'winver', id: win.id, arch});
    }
    case 'openPath': return call('openPath', {path: data.path});
    case 'elevate':
    case 'relaunchAdmin': return relaunchAdmin();
    case 'easyBios':
      if (!await confirmAction('Reiniciar en la BIOS', 'La PC se va a reiniciar en 5 segundos y entra directo a la configuración UEFI.\n\nGuardá lo que tengas abierto y dejá el pendrive conectado. En la BIOS buscá «Boot Override» o «Boot Menu» y elegí el USB.', 'Reiniciar')) return;
      await call('rebootFirmware');
      return toast('Reiniciando en 5 segundos…');
    case 'openGuide': return call('openGuide');
    case 'easyFindBackup': {
      const manifest = state.wizard?.plan?.backupManifest;
      const tryPaths = manifest ? [manifest, ...'DEFGHIJKLMNOPQRSTUVWXYZ'.split('').map(l => l + manifest.slice(1))] : [];
      for (const p of tryPaths) {
        try { state.snapshot = await call('loadSnapshot', {path: p}); break; } catch { /* sigue */ }
      }
      if (!state.snapshot) {
        const dir = await folder();
        if (!dir) return;
        state.snapshot = await call('loadSnapshot', {path: dir.replace(/\\+$/, '') + '\\respaldo.json'});
      }
      easyDefaults().postSeeded = false;
      return render();
    }
    case 'copy':
      if (state.logs.length) { await call('copy', {text: state.logs.join('\n')}); toast('Registro copiado.'); }
      return;
    case 'select':
    case 'clear':
      if (action === 'clear') sets[data.group].clear();
      main.querySelectorAll('input[data-group="' + CSS.escape(data.group) + '"]:not(:disabled)').forEach(field => {
        field.checked = action === 'select';
        if (field.checked) sets[data.group].add(field.dataset.id);
      });
      return updateCounts(data.group);
    case 'choosePath': {
      const picked = await folder(state[data.field]);
      if (picked) { state[data.field] = picked; render(); }
      return;
    }
    case 'add': {
      const item = await call('add', {directory: data.directory === 'true'});
      if (item && state.local) {
        state.local.backup = state.local.backup.filter(entry => entry.id !== item.id).concat(item);
        sets.backup.add(item.id);
        state.backupFilter = '';
        state.backupGroup = 'all';
        render();
      }
      return;
    }
    case 'backup': {
      const selected = ids('backup');
      const path = state.backupPath;
      const same = await call('diskCheck', {path});
      const risk = same === true ? '\n\nEse destino pertenece al disco físico de Windows.' : '';
      if (!await confirmAction('Crear respaldo', 'Guardar ' + selected.length + ' elementos en ' + path + '. La copia queda en archivos locales sin cifrar.' + risk, 'Guardar', same === true)) return;
      const result = await call('backup', {path, ids: selected, allowSameDisk: same === true});
      if (result) {
        state.claimSnapshot = true;
        sets.restore.clear();
        state.snapshot = await call('loadSnapshot', {path: result.manifest});
        report(result, 'Respaldo guardado. Podés verificarlo desde Restaurar respaldo.');
      }
      return render();
    }
    case 'recent':
    case 'openSnapshot': {
      state.claimSnapshot = true;
      const loaded = action === 'recent' ? await call('loadSnapshot', {path: state.hardware?.recent}) : await call('openSnapshot');
      if (loaded) { sets.restore.clear(); state.snapshot = loaded; }
      return render();
    }
    case 'restorePath': {
      const item = state.snapshot.targets.find(target => target.id === data.id);
      const picked = await call('restorePath', {id: data.id, initial: item.path});
      if (picked) { item.path = picked; sets.restore.add(item.id); render(); }
      return;
    }
    case 'verify': return report(await call('verify'), 'Integridad verificada. Revisá Actividad si el respaldo registró omisiones.');
    case 'restore': {
      const selected = state.snapshot.targets.filter(item => sets.restore.has(item.id));
      if (selected.some(item => !item.path)) throw new Error('Elegí el destino de los elementos personalizados.');
      const mode = state.replace ? 'Los archivos distintos se reemplazarán y se guardará una copia .bak.' : 'Los archivos distintos que ya existan se conservarán.';
      if (!await confirmAction('Restaurar respaldo', 'Restaurar ' + selected.length + ' elementos a las rutas de la tabla.\n\n' + mode, 'Restaurar')) return;
      return report(await call('restore', {ids: ids('restore'), paths: Object.fromEntries(selected.map(item => [item.id, item.path])), replace: state.replace}), 'Restauración completada.');
    }
    case 'move':
    case 'undoFolders': {
      const undo = action === 'undoFolders';
      const message = undo ? 'Windows volverá a usar las rutas anteriores. Los archivos creados en el destino nuevo quedarán en esa ubicación.' :
        'Copiar el contenido a ' + state.folderPath + ' y cambiar las ubicaciones registradas en Windows. Los originales se conservan.';
      if (!await confirmAction(undo ? 'Revertir ubicaciones' : 'Cambiar ubicaciones', message)) return;
      report(await call(action, {ids: ids('folders'), path: state.folderPath}), 'Ubicaciones actualizadas.');
      return discover('local');
    }
    case 'installApps':
    case 'downloadApps': {
      const install = action === 'installApps';
      const selected = state.local.apps.filter(item => sets.apps.has(item.id));
      const path = install ? null : await folder(state.downloads);
      if (!install && !path) return;
      const details = [selected.map(item => item.name).join(', ')];
      if (selected.some(item => item.source === 'WinGet')) details.push('WinGet acepta los acuerdos de los paquetes seleccionados.');
      const manual = selected.filter(item => item.source === 'Official').map(item => item.name);
      if (install && manual.length) details.push('Instalación manual después de descargar: ' + manual.join(', ') + '.');
      if (!await confirmAction(install ? 'Instalar programas' : 'Descargar instaladores', details.join('\n\n'), install ? 'Instalar' : 'Descargar')) return;
      if (path) state.downloads = path;
      report(await call('packages', {ids: ids('apps'), path, install}), 'Programas procesados. Revisá Actividad para ver las ubicaciones.');
      if (install) return discover('versions');
      return render();
    }
    case 'downloadAsus': {
      const path = await folder();
      if (path) report(await call('downloadAsus', {ids: ids('asus'), path}), 'Controladores de ASUS descargados.');
      return;
    }
    case 'downloadUpdate':
    case 'installUpdate': {
      const install = action === 'installUpdate';
      if (!await confirmAction(install ? 'Instalar controladores' : 'Descargar controladores',
        'Windows Update procesará ' + sets.updates.size + ' controladores y aceptará sus licencias.')) return;
      report(await call('applyUpdates', {ids: ids('updates'), install}), 'Controladores procesados.');
      sets.updates.clear();
      return discover('updates');
    }
    case 'exportDrivers':
    case 'importDrivers': {
      const path = await folder();
      if (!path) return;
      if (action === 'importDrivers' && !await confirmAction('Instalar desde carpeta', 'Agregar los INF de ' + path + ' y aplicar los compatibles.', 'Instalar')) return;
      return report(await call(action, {path}), action === 'exportDrivers' ? 'Copia de controladores exportada.' : 'Controladores procesados.');
    }
    case 'removeApps': {
      const names = state.local.inbox.filter(item => sets.inbox.has(item.id)).map(item => item.label);
      if (!await confirmAction('Desinstalar aplicaciones', 'Se quitarán de tu cuenta:\n\n' + names.join('\n'), 'Desinstalar', true)) return;
      report(await call('removeApps', {ids: ids('inbox')}), 'Aplicaciones procesadas.');
      sets.inbox.clear();
      return discover('inbox');
    }
    case 'applyTweaks':
    case 'revertTweaks': {
      const undo = action === 'revertTweaks';
      const names = state.local.tweaks.filter(item => sets.tweaks.has(item.id)).map(item => item.label);
      if (!await confirmAction(undo ? 'Revertir ajustes' : 'Aplicar ajustes', names.join('\n'))) return;
      report(await call('tweaks', {ids: ids('tweaks'), undo}), 'Ajustes procesados. Volvé a iniciar sesión para actualizar el Explorador.');
      return discover('local');
    }
    default: return;
  }
}

bridge?.addEventListener('message', ({data}) => {
  if (data.kind === 'reply') {
    const pending = requests.get(data.id);
    if (!pending) return;
    requests.delete(data.id);
    if (data.error) pending.reject(new Error(data.error));
    else pending.resolve(data.result);
    return;
  }
  if (data.kind === 'notice') toast(data.message);
  if (data.kind === 'job') {
    state.busy = true;
    $('job').hidden = false;
    $('job').innerHTML = '<div class="job-label"><span class="spinner" aria-hidden="true"></span><span id="job-label">' + h(data.title) +
      '…</span></div><div class="actions">' + go('Ver actividad', 'activity', 'secondary compact', 'e9d9') +
      button('Detener', 'cancel', 'danger compact', 'e71a') + '</div>';
    $('announcer').textContent = data.title;
    render();
  }
  if (data.kind === 'jobDone') {
    state.busy = false;
    $('job').hidden = true;
    $('announcer').textContent = data.canceled ? 'Tarea detenida.' : data.error ? 'La tarea terminó con error.' : 'Tarea terminada.';
    if (data.canceled) toast('Se detuvieron los pasos pendientes.');
    render();
  }
  if (data.kind === 'log') {
    state.logs.push(data.message);
    const consoleEl = $('console');
    if (consoleEl) {
      if (state.logs.length === 1) consoleEl.innerHTML = '';
      consoleEl.insertAdjacentHTML('beforeend', formatLogLine(data.message));
      consoleEl.scrollTop = consoleEl.scrollHeight;
    }
    const label = $('job-label');
    if (label && data.message.length <= 150) label.textContent = data.message;
    markPage();
  }
});

document.addEventListener('click', event => {
  const target = event.target.closest('button');
  if (target?.dataset.action === 'showHelp') {
    event.preventDefault();
    event.stopPropagation();
    return runAction('showHelp', target.dataset);
  }
  if (target?.dataset.page) return navigate(target.dataset.page, target.dataset.tab);
  if (target?.dataset.action) return runAction(target.dataset.action, target.dataset).catch(error => toast(error.message, true));

  // Click anywhere on a selectable table row to toggle its checkbox
  if (!event.target.closest('input, a, label, select')) {
    const tr = event.target.closest('tbody tr.selectable');
    const box = tr?.querySelector('input[data-group]:not(:disabled)');
    if (box) {
      box.checked = !box.checked;
      box.dispatchEvent(new Event('change', {bubbles: true}));
    }
  }
});

document.addEventListener('keydown', event => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
    const searchInput = main.querySelector('.search');
    if (searchInput) {
      event.preventDefault();
      searchInput.focus();
      searchInput.select();
    }
  } else if (event.key === 'F5') {
    event.preventDefault();
    scan();
  }
});

document.querySelector('.skip').addEventListener('click', event => {
  event.preventDefault();
  main.focus();
});

document.addEventListener('input', event => {
  const field = event.target;
  if (field.id === 'backup-filter' || field.id === 'app-filter' || field.id === 'installed-filter') {
    const start = field.selectionStart;
    const end = field.selectionEnd;
    const key = field.id === 'backup-filter' ? 'backupFilter' : field.id === 'app-filter' ? 'appFilter' : 'installedFilter';
    state[key] = field.value;
    render();
    const next = $(field.id);
    next?.setSelectionRange(start, end);
  } else if (field.id === 'usb-local-user') {
    state.unattend.localUser = field.value;
  }
});

document.addEventListener('change', event => {
  const field = event.target;
  if (field.matches('input[data-unattend]')) {
    state.unattend[field.dataset.unattend] = field.checked;
  } else if (field.matches('input[data-select-all]')) {
    const group = field.dataset.selectAll;
    const checked = field.checked;
    main.querySelectorAll('input[data-group="' + CSS.escape(group) + '"]:not(:disabled)').forEach(box => {
      box.checked = checked;
      if (checked) sets[group].add(box.dataset.id);
      else sets[group].delete(box.dataset.id);
    });
    updateCounts(group);
  } else if (field.matches('input[data-group]')) {
    const {group, id} = field.dataset;
    if (field.checked) sets[group].add(id);
    else sets[group].delete(id);
    updateCounts(group);
  } else if (field.id === 'show-missing') {
    state.showMissing = field.checked;
    render();
  } else if (field.id === 'replace') state.replace = field.checked;
  else if (field.id === 'plan-runtimes') state.planDraft.installGamingRuntimes = field.checked;
  else if (field.id === 'plan-copy-exe') state.planDraft.copyExe = field.checked;
});

navigation();
render();
applyTheme(localStorage.getItem('theme') === 'light' ? 'light' : 'dark');
scan();
