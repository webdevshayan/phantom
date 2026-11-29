// Phantom chrome renderer. All decisions live in the native core: this
// script decodes the bincode snapshot, paints the chrome and forwards
// raw input upward as flat command parameters. No navigation, tab,
// policy or settings logic happens here, and no JSON crosses the state
// channel in either direction.

var __pcRoots = ['phantom://', 'https://phantom.localhost/'];
var __pcRootIndex = 0;
var __pcState = null;
var __pcDevTools = null;
var __pcPaintSettings = null;
var __pcIcons = {
  search: 'M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z',
  back: 'M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z',
  forward: 'M4 13h12.17l-5.59 5.59L12 20l8-8-8-8-1.42 1.41L16.17 11H4v2z',
  reload: 'M17.65 6.35C16.2 4.9 14.21 4 12 4c-4.42 0-7.99 3.58-8 8s3.57 8 8 8c3.73 0 6.84-2.55 7.73-5.96h-2.17c-.82 2.33-3.04 4-5.56 4-3.31 0-6-2.69-6-6s2.69-6 6-6c1.66 0 3.14.69 4.22 1.78L13 11h7V4l-2.35 2.35z',
  more: 'M12 8c1.1 0 2-.9 2-2s-.9-2-2-2-2 .9-2 2 .9 2 2 2zm0 2c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm0 6c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z',
  close: 'M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z',
  add: 'M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z'
};

function __pcFetch(path) {
  var attempt = function (index) {
    return fetch(__pcRoots[index] + path, { cache: 'no-store' }).then(function (response) {
      return response.arrayBuffer();
    });
  };
  return attempt(__pcRootIndex).catch(function () {
    __pcRootIndex = 1;
    return attempt(1);
  });
}

function __pcSendEvent(kind, raw) {
  var url = __pcRoots[__pcRootIndex] + 'event/' + kind + '?raw=' + encodeURIComponent(raw);
  fetch(url, { mode: 'no-cors', cache: 'no-store' }).catch(function () {});
}

function __pcCmd(name, query) {
  return __pcFetch('cmd/' + name + (query ? '?' + query : '')).then(function (bytes) {
    __pcApply(bytes);
  }).catch(function () {});
}

function __pcRefresh() {
  return __pcFetch('state').then(function (bytes) {
    __pcApply(bytes);
  }).catch(function () {});
}

function __pcWake() {
  __pcRefresh();
  if (__pcState && __pcState.overlay === 3) { __pcRefreshDevTools(); }
}

window.__phantomWake = __pcWake;
window.__phantomSendEvent = __pcSendEvent;

function __pcApply(bytes) {
  var state = __pcDecode(bytes);
  if (!state) { return; }
  __pcState = state;
  __pcPaint();
}

function __pcRefreshDevTools() {
  __pcFetch('devtools').then(function (bytes) {
    __pcDevTools = __pcDecodeDevTools(bytes);
    __pcPaintDevTools();
  }).catch(function () {});
}

// Binary snapshot decoder. Field order and widths mirror wire.rs exactly:
// u64 revision, bool dark, ten u32 colors, string omnibox, two bools,
// u32 tab count, string active tab id, vector of tab rows, three bools,
// two u8 codes plus three bools, u8 overlay.
function __pcDecode(bytes) {
  try {
    var view = new DataView(bytes);
    var offset = 0;
    var u64 = function () { var v = view.getBigUint64(offset, true); offset += 8; return Number(v); };
    var u32 = function () { var v = view.getUint32(offset, true); offset += 4; return v; };
    var u8 = function () { var v = view.getUint8(offset); offset += 1; return v; };
    var flag = function () { return u8() !== 0; };
    var text = new TextDecoder();
    var str = function () {
      var length = u64();
      var value = text.decode(new Uint8Array(bytes, offset, length));
      offset += length;
      return value;
    };
    var revision = u64();
    var dark = flag();
    var theme = {
      surface: u32(), surfaceContainer: u32(), surfaceContainerHigh: u32(),
      onSurface: u32(), onSurfaceVariant: u32(), outline: u32(),
      primary: u32(), onPrimary: u32(), danger: u32(), divider: u32()
    };
    var omnibox = str();
    var canBack = flag();
    var canForward = flag();
    var tabCount = u32();
    var activeTabId = str();
    var tabs = [];
    var rows = u64();
    for (var i = 0; i < rows; i++) {
      var id = str();
      var title = str();
      var url = str();
      var active = flag();
      tabs.push({ id: id, title: title, url: url, active: active });
    }
    var menu = { splitVisible: flag(), splitActive: flag(), updatesVisible: flag() };
    var prefs = { theme: u8(), engine: u8(), splitScreen: flag(), adBlocker: flag(), autoUpdate: flag() };
    var overlay = u8();
    return {
      revision: revision, dark: dark, theme: theme, omnibox: omnibox,
      canBack: canBack, canForward: canForward, tabCount: tabCount,
      activeTabId: activeTabId, tabs: tabs, menu: menu, prefs: prefs, overlay: overlay
    };
  } catch (error) {
    return null;
  }
}

// Developer tools feed decoder: console vector then network vector.
function __pcDecodeDevTools(bytes) {
  try {
    var view = new DataView(bytes);
    var offset = 0;
    var u64 = function () { var v = view.getBigUint64(offset, true); offset += 8; return Number(v); };
    var u32 = function () { var v = view.getUint32(offset, true); offset += 4; return v; };
    var text = new TextDecoder();
    var str = function () {
      var length = u64();
      var value = text.decode(new Uint8Array(bytes, offset, length));
      offset += length;
      return value;
    };
    var console = [];
    var consoleRows = u64();
    for (var i = 0; i < consoleRows; i++) {
      var level = str();
      var message = str();
      var at = u64();
      console.push({ level: level, message: message, atMs: at });
    }
    var network = [];
    var networkRows = u64();
    for (var j = 0; j < networkRows; j++) {
      var method = str();
      var url = str();
      var status = u32();
      var duration = u64();
      var atMs = u64();
      network.push({ method: method, url: url, status: status, durationMs: duration, atMs: atMs });
    }
    return { console: console, network: network };
  } catch (error) {
    return null;
  }
}

function __pcColor(argb) {
  var r = (argb >>> 16) & 0xFF;
  var g = (argb >>> 8) & 0xFF;
  var b = argb & 0xFF;
  var a = (argb >>> 24) & 0xFF;
  if (a === 0xFF) {
    return '#' + ((r < 16 ? '0' : '') + r.toString(16)) + ((g < 16 ? '0' : '') + g.toString(16)) + ((b < 16 ? '0' : '') + b.toString(16));
  }
  return 'rgba(' + r + ',' + g + ',' + b + ',' + (a / 255).toFixed(3) + ')';
}

function __pcIcon(path, label) {
  var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  var shape = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  shape.setAttribute('d', path);
  svg.appendChild(shape);
  if (label) { svg.setAttribute('aria-label', label); }
  return svg;
}

function __pcButton(path, label) {
  var button = document.createElement('button');
  button.className = 'pc-iconbtn';
  button.type = 'button';
  button.setAttribute('aria-label', label);
  button.appendChild(__pcIcon(path));
  return button;
}

function __pcBuildChrome() {
  if (document.getElementById('phantom-chrome')) { return; }

  var root = document.createElement('div');
  root.id = 'phantom-chrome';

  var head = document.createElement('div');
  head.className = 'pc-head';

  var row1 = document.createElement('div');
  row1.className = 'pc-row pc-row1';
  var pill = document.createElement('div');
  pill.className = 'pc-pill';
  var pillIcon = __pcIcon(__pcIcons.search);
  pillIcon.className = 'pc-pill-icon';
  var omnibox = document.createElement('input');
  omnibox.id = 'pc-omnibox';
  omnibox.type = 'text';
  omnibox.placeholder = 'Search or type URL';
  omnibox.setAttribute('enterkeyhint', 'go');
  omnibox.setAttribute('autocomplete', 'off');
  omnibox.setAttribute('autocapitalize', 'off');
  omnibox.setAttribute('spellcheck', 'false');
  pill.appendChild(pillIcon);
  pill.appendChild(omnibox);
  row1.appendChild(pill);

  var row2 = document.createElement('div');
  row2.className = 'pc-row pc-row2';
  var backBtn = __pcButton(__pcIcons.back, 'Back');
  backBtn.id = 'pc-back';
  var forwardBtn = __pcButton(__pcIcons.forward, 'Forward');
  forwardBtn.id = 'pc-forward';
  var reloadBtn = __pcButton(__pcIcons.reload, 'Reload');
  reloadBtn.id = 'pc-reload';
  var spacer = document.createElement('div');
  spacer.className = 'pc-spacer';
  var tabBadge = document.createElement('button');
  tabBadge.id = 'pc-tabs-btn';
  tabBadge.className = 'pc-tabbadge';
  tabBadge.type = 'button';
  tabBadge.setAttribute('aria-label', 'Tab switcher');
  var menuBtn = __pcButton(__pcIcons.more, 'More options');
  menuBtn.id = 'pc-menu-btn';
  row2.appendChild(backBtn);
  row2.appendChild(forwardBtn);
  row2.appendChild(reloadBtn);
  row2.appendChild(spacer);
  row2.appendChild(tabBadge);
  row2.appendChild(menuBtn);

  head.appendChild(row1);
  head.appendChild(row2);

  var menu = document.createElement('div');
  menu.id = 'pc-menu';
  menu.className = 'pc-menu';

  function menuItem(id, label) {
    var item = document.createElement('button');
    item.id = id;
    item.type = 'button';
    item.className = 'pc-menuitem';
    item.textContent = label;
    menu.appendChild(item);
    return item;
  }

  var menuNewTab = menuItem('pc-menu-newtab', 'New tab');
  var menuSplit = menuItem('pc-menu-split', 'Split view');
  var menuDevTools = menuItem('pc-menu-devtools', 'Developer tools');
  var menuSettings = menuItem('pc-menu-settings', 'Settings');
  var menuUpdates = menuItem('pc-menu-updates', 'Check for updates');

  var tabsSheet = document.createElement('div');
  tabsSheet.id = 'pc-sheet-tabs';
  tabsSheet.className = 'pc-sheet';
  var tabsHead = document.createElement('div');
  tabsHead.className = 'pc-sheet-head';
  tabsHead.textContent = 'Tabs';
  var tabsCloseSpacer = document.createElement('div');
  tabsCloseSpacer.className = 'pc-spacer';
  var tabsClose = __pcButton(__pcIcons.close, 'Close tab switcher');
  tabsHead.appendChild(tabsCloseSpacer);
  tabsHead.appendChild(tabsClose);
  var tabList = document.createElement('div');
  tabList.id = 'pc-tablist';
  tabList.className = 'pc-sheet-body';
  var tabFab = document.createElement('button');
  tabFab.id = 'pc-fab';
  tabFab.className = 'pc-fab';
  tabFab.type = 'button';
  tabFab.appendChild(__pcIcon(__pcIcons.add));
  tabFab.appendChild(document.createTextNode('New tab'));
  tabsSheet.appendChild(tabsHead);
  tabsSheet.appendChild(tabList);
  tabsSheet.appendChild(tabFab);

  var settingsSheet = document.createElement('div');
  settingsSheet.id = 'pc-sheet-settings';
  settingsSheet.className = 'pc-sheet';
  var settingsHead = document.createElement('div');
  settingsHead.className = 'pc-sheet-head';
  settingsHead.textContent = 'Settings';
  var settingsCloseSpacer = document.createElement('div');
  settingsCloseSpacer.className = 'pc-spacer';
  var settingsClose = __pcButton(__pcIcons.close, 'Close settings');
  settingsHead.appendChild(settingsCloseSpacer);
  settingsHead.appendChild(settingsClose);
  var settingsBody = document.createElement('div');
  settingsBody.id = 'pc-settings';
  settingsBody.className = 'pc-sheet-body';
  settingsSheet.appendChild(settingsHead);
  settingsSheet.appendChild(settingsBody);
  __pcBuildSettings(settingsBody);

  var devToolsSheet = document.createElement('div');
  devToolsSheet.id = 'pc-sheet-devtools';
  devToolsSheet.className = 'pc-sheet';
  var devToolsHead = document.createElement('div');
  devToolsHead.className = 'pc-sheet-head';
  devToolsHead.textContent = 'Developer tools';
  var devToolsClearSpacer = document.createElement('div');
  devToolsClearSpacer.className = 'pc-spacer';
  var devToolsClear = document.createElement('button');
  devToolsClear.id = 'pc-devtools-clear';
  devToolsClear.type = 'button';
  devToolsClear.className = 'pc-menuitem';
  devToolsClear.textContent = 'Clear';
  var devToolsCloseSpacer = document.createElement('div');
  devToolsCloseSpacer.className = 'pc-spacer';
  var devToolsClose = __pcButton(__pcIcons.close, 'Close developer tools');
  devToolsHead.appendChild(devToolsClearSpacer);
  devToolsHead.appendChild(devToolsClear);
  devToolsHead.appendChild(devToolsCloseSpacer);
  devToolsHead.appendChild(devToolsClose);
  var devToolsBody = document.createElement('div');
  devToolsBody.id = 'pc-devtools';
  devToolsBody.className = 'pc-sheet-body';
  devToolsSheet.appendChild(devToolsHead);
  devToolsSheet.appendChild(devToolsBody);

  root.appendChild(head);
  root.appendChild(menu);
  root.appendChild(tabsSheet);
  root.appendChild(settingsSheet);
  root.appendChild(devToolsSheet);
  document.body.appendChild(root);

  omnibox.addEventListener('keydown', function (event) {
    if (event.key === 'Enter') {
      var value = omnibox.value;
      omnibox.blur();
      __pcCmd('navigate', 'input=' + encodeURIComponent(value));
    }
  });
  backBtn.addEventListener('click', function () { __pcCmd('back'); });
  forwardBtn.addEventListener('click', function () { __pcCmd('forward'); });
  reloadBtn.addEventListener('click', function () { __pcCmd('reload'); });
  tabBadge.addEventListener('click', function () { __pcCmd('overlay', 'code=1'); });
  tabsClose.addEventListener('click', function () { __pcCmd('overlay', 'code=0'); });
  tabFab.addEventListener('click', function () { __pcCmd('new_tab'); });
  settingsClose.addEventListener('click', function () { __pcCmd('overlay', 'code=0'); });
  devToolsClose.addEventListener('click', function () { __pcCmd('overlay', 'code=0'); });
  devToolsClear.addEventListener('click', function () { __pcCmd('clear_devtools'); });
  menuBtn.addEventListener('click', function (event) {
    event.stopPropagation();
    menu.classList.toggle('open');
  });
  document.addEventListener('click', function (event) {
    if (!menu.contains(event.target)) { menu.classList.remove('open'); }
  });
  menuNewTab.addEventListener('click', function () { menu.classList.remove('open'); __pcCmd('new_tab'); });
  menuSplit.addEventListener('click', function () { menu.classList.remove('open'); __pcCmd('split'); });
  menuDevTools.addEventListener('click', function () { menu.classList.remove('open'); __pcCmd('overlay', 'code=3'); });
  menuSettings.addEventListener('click', function () { menu.classList.remove('open'); __pcCmd('overlay', 'code=2'); });
  menuUpdates.addEventListener('click', function () {
    menu.classList.remove('open');
    __pcCmd('navigate', 'input=' + encodeURIComponent('https://github.com/webdevshayan/phantom/releases'));
  });

  __pcPaint();
}

function __pcBuildSettings(body) {
  function section(label) {
    var heading = document.createElement('div');
    heading.className = 'pc-section';
    heading.textContent = label;
    body.appendChild(heading);
  }
  function divider() {
    var line = document.createElement('div');
    line.className = 'pc-divider';
    body.appendChild(line);
  }
  function radio(name, code, label) {
    var row = document.createElement('label');
    row.className = 'pc-option';
    var input = document.createElement('input');
    input.type = 'radio';
    input.name = name;
    input.value = String(code);
    var main = document.createElement('div');
    main.className = 'pc-option-main';
    var title = document.createElement('div');
    title.className = 'pc-option-title';
    title.textContent = label;
    main.appendChild(title);
    row.appendChild(input);
    row.appendChild(main);
    input.addEventListener('change', function () {
      if (!input.checked) { return; }
      __pcCmd(name, 'code=' + code);
    });
    body.appendChild(row);
    return input;
  }
  function toggle(key, label) {
    var row = document.createElement('label');
    row.className = 'pc-option';
    var main = document.createElement('div');
    main.className = 'pc-option-main';
    var title = document.createElement('div');
    title.className = 'pc-option-title';
    title.textContent = label;
    var sub = document.createElement('div');
    sub.className = 'pc-option-sub';
    sub.textContent = key;
    main.appendChild(title);
    main.appendChild(sub);
    var shell = document.createElement('div');
    shell.className = 'pc-switch';
    var track = document.createElement('div');
    track.className = 'pc-switch-track';
    var thumb = document.createElement('div');
    thumb.className = 'pc-switch-thumb';
    var input = document.createElement('input');
    input.type = 'checkbox';
    input.dataset.flagKey = key;
    shell.appendChild(input);
    shell.appendChild(track);
    shell.appendChild(thumb);
    row.appendChild(main);
    row.appendChild(shell);
    input.addEventListener('change', function () {
      __pcCmd('flag', 'key=' + encodeURIComponent(key) + '&value=' + (input.checked ? 1 : 0));
    });
    body.appendChild(row);
    return input;
  }

  section('Theme');
  var themeLight = radio('theme', 0, 'Light');
  var themeDark = radio('theme', 1, 'Dark');
  var themeFollow = radio('theme', 2, 'Follow device');
  divider();
  section('Search engine');
  var engineGoogle = radio('engine', 0, 'Google');
  var engineDuck = radio('engine', 1, 'DuckDuckGo');
  var engineBing = radio('engine', 2, 'Bing');
  var engineStartpage = radio('engine', 3, 'Startpage');
  divider();
  section('Feature flags');
  var splitSwitch = toggle('enable_split_screen', 'Split screen');
  var adBlockSwitch = toggle('enable_ad_blocker', 'Ad blocker');
  var autoUpdateSwitch = toggle('enable_auto_update', 'Auto update');

  __pcPaintSettings = function (prefs) {
    themeLight.checked = prefs.theme === 0;
    themeDark.checked = prefs.theme === 1;
    themeFollow.checked = prefs.theme === 2;
    engineGoogle.checked = prefs.engine === 0;
    engineDuck.checked = prefs.engine === 1;
    engineBing.checked = prefs.engine === 2;
    engineStartpage.checked = prefs.engine === 3;
    splitSwitch.checked = prefs.splitScreen;
    adBlockSwitch.checked = prefs.adBlocker;
    autoUpdateSwitch.checked = prefs.autoUpdate;
  };
}

function __pcPaint() {
  var root = document.getElementById('phantom-chrome');
  if (!root || !__pcState) { return; }
  var state = __pcState;
  var theme = state.theme;
  root.style.setProperty('--pc-surface', __pcColor(theme.surface));
  root.style.setProperty('--pc-container', __pcColor(theme.surfaceContainer));
  root.style.setProperty('--pc-container-high', __pcColor(theme.surfaceContainerHigh));
  root.style.setProperty('--pc-on-surface', __pcColor(theme.onSurface));
  root.style.setProperty('--pc-on-surface-variant', __pcColor(theme.onSurfaceVariant));
  root.style.setProperty('--pc-outline', __pcColor(theme.outline));
  root.style.setProperty('--pc-primary', __pcColor(theme.primary));
  root.style.setProperty('--pc-on-primary', __pcColor(theme.onPrimary));
  root.style.setProperty('--pc-danger', __pcColor(theme.danger));
  root.style.setProperty('--pc-divider', __pcColor(theme.divider));

  var head = root.querySelector('.pc-head');
  document.documentElement.style.setProperty('--pc-head-h', (head ? head.offsetHeight : 104) + 'px');

  var omnibox = document.getElementById('pc-omnibox');
  if (omnibox && document.activeElement !== omnibox && omnibox.value !== state.omnibox) {
    omnibox.value = state.omnibox;
  }
  document.getElementById('pc-back').disabled = !state.canBack;
  document.getElementById('pc-forward').disabled = !state.canForward;
  document.getElementById('pc-tabs-btn').textContent = String(state.tabCount);

  document.getElementById('pc-menu-split').textContent = state.menu.splitActive ? 'Exit split view' : 'Split view';
  document.getElementById('pc-menu-split').style.display = state.menu.splitVisible ? '' : 'none';
  document.getElementById('pc-menu-updates').style.display = state.menu.updatesVisible ? '' : 'none';

  document.getElementById('pc-sheet-tabs').classList.toggle('open', state.overlay === 1);
  document.getElementById('pc-sheet-settings').classList.toggle('open', state.overlay === 2);
  document.getElementById('pc-sheet-devtools').classList.toggle('open', state.overlay === 3);

  __pcPaintTabs(state);
  if (typeof __pcPaintSettings === 'function') { __pcPaintSettings(state.prefs); }
  if (state.overlay === 3) { __pcRefreshDevTools(); }
  __pcPaintDevTools();
}

function __pcPaintTabs(state) {
  var list = document.getElementById('pc-tablist');
  if (!list) { return; }
  list.textContent = '';
  state.tabs.forEach(function (tab, index) {
    var row = document.createElement('div');
    row.className = 'pc-tabrow' + (tab.active ? ' active' : '');
    row.draggable = true;
    var dot = document.createElement('span');
    dot.className = 'pc-dot';
    var main = document.createElement('div');
    main.className = 'pc-tabmain';
    var title = document.createElement('div');
    title.className = 'pc-tabtitle';
    title.textContent = tab.title || tab.url;
    var url = document.createElement('div');
    url.className = 'pc-taburl';
    url.textContent = tab.url;
    main.appendChild(title);
    main.appendChild(url);
    var close = __pcButton(__pcIcons.close, 'Close tab');
    close.addEventListener('click', function (event) {
      event.stopPropagation();
      __pcCmd('close', 'id=' + encodeURIComponent(tab.id));
    });
    row.appendChild(dot);
    row.appendChild(main);
    row.appendChild(close);
    row.addEventListener('click', function () {
      __pcCmd('select', 'id=' + encodeURIComponent(tab.id));
    });
    row.addEventListener('dragstart', function (event) {
      event.dataTransfer.setData('text/plain', String(index));
    });
    row.addEventListener('dragover', function (event) { event.preventDefault(); });
    row.addEventListener('drop', function (event) {
      event.preventDefault();
      var from = parseInt(event.dataTransfer.getData('text/plain'), 10);
      if (!isNaN(from) && from !== index) {
        __pcCmd('reorder', 'from=' + from + '&to=' + index);
      }
    });
    list.appendChild(row);
  });
  if (state.tabs.length === 0) {
    var empty = document.createElement('div');
    empty.className = 'pc-empty';
    empty.textContent = 'No tabs yet.';
    list.appendChild(empty);
  }
}

function __pcPaintDevTools() {
  var body = document.getElementById('pc-devtools');
  if (!body || !__pcState || __pcState.overlay !== 3) { return; }
  var feed = __pcDevTools || { console: [], network: [] };
  body.textContent = '';

  var consoleHeading = document.createElement('div');
  consoleHeading.className = 'pc-section';
  consoleHeading.textContent = 'Console';
  body.appendChild(consoleHeading);
  var consoleList = document.createElement('div');
  consoleList.className = 'pc-loglist';
  if (feed.console.length === 0) {
    var consoleEmpty = document.createElement('div');
    consoleEmpty.className = 'pc-empty';
    consoleEmpty.textContent = 'No console output yet.';
    consoleList.appendChild(consoleEmpty);
  }
  feed.console.forEach(function (entry) {
    var line = document.createElement('div');
    line.className = 'pc-log ' + entry.level;
    var meta = document.createElement('span');
    meta.className = 'pc-logmeta';
    meta.textContent = entry.level;
    line.appendChild(meta);
    line.appendChild(document.createTextNode(entry.message));
    consoleList.appendChild(line);
  });
  body.appendChild(consoleList);

  var networkHeading = document.createElement('div');
  networkHeading.className = 'pc-section';
  networkHeading.textContent = 'Network';
  body.appendChild(networkHeading);
  var networkList = document.createElement('div');
  networkList.className = 'pc-loglist';
  if (feed.network.length === 0) {
    var networkEmpty = document.createElement('div');
    networkEmpty.className = 'pc-empty';
    networkEmpty.textContent = 'No requests yet.';
    networkList.appendChild(networkEmpty);
  }
  feed.network.forEach(function (entry) {
    var line = document.createElement('div');
    line.className = 'pc-log' + (entry.status === 0 ? ' error' : '');
    var meta = document.createElement('span');
    meta.className = 'pc-logmeta';
    meta.textContent = entry.method + ' ' + entry.status + ' ' + entry.durationMs + 'ms';
    line.appendChild(meta);
    line.appendChild(document.createTextNode(entry.url));
    networkList.appendChild(line);
  });
  body.appendChild(networkList);
}

__pcRefresh();
if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', __pcBuildChrome);
} else {
  __pcBuildChrome();
}

var __pcMedia = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
if (__pcMedia) {
  var __pcOnScheme = function (event) {
    __pcCmd('scheme', 'dark=' + (event.matches ? 1 : 0));
  };
  if (__pcMedia.addEventListener) { __pcMedia.addEventListener('change', __pcOnScheme); }
  else if (__pcMedia.addListener) { __pcMedia.addListener(__pcOnScheme); }
}
