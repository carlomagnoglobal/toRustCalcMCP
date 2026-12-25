// The page of rcalc-web.

const $ = (id) => document.getElementById(id);

// Make an element with attributes and children.
function make(tag, attributes = {}, ...children) {
    const element = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
    element.append(...children);
    return element;
}

// Colours, language and width.

function translate() {
    for (const node of document.querySelectorAll('[data-text]')) {
        node.textContent = Settings.text(node.dataset.text);
    }
    for (const node of document.querySelectorAll('[data-label]')) {
        const text = Settings.text(node.dataset.label);
        node.setAttribute('aria-label', text);
        if (node.matches('button, select')) node.title = text;
    }
    for (const node of document.querySelectorAll('[data-placeholder]')) {
        node.placeholder = Settings.text(node.dataset.placeholder);
    }
    $('english').hidden = Settings.language === 'en';
    showFound();
}

function setUpControls() {
    for (const [code, texts] of Object.entries(LANGUAGES)) {
        $('language').append(make('option', { value: code, lang: code }, texts.name));
    }
    $('language').value = Settings.language;
    $('language').addEventListener('change', () => {
        Settings.setLanguage($('language').value);
        Settings.write('language', Settings.language);
        translate();
    });

    const themes = [...document.querySelectorAll('[data-theme-choice]')];
    const mark = () => {
        for (const button of themes) {
            button.setAttribute('aria-pressed', button.dataset.themeChoice === Settings.theme);
        }
    };
    for (const button of themes) {
        button.addEventListener('click', () => {
            Settings.setTheme(button.dataset.themeChoice);
            Settings.write('theme', Settings.theme);
            mark();
        });
    }
    mark();

    $('wide').setAttribute('aria-pressed', Settings.wide);
    $('wide').addEventListener('click', () => {
        Settings.setWide(!Settings.wide);
        Settings.write('wide', Settings.wide ? 'yes' : 'no');
        $('wide').setAttribute('aria-pressed', Settings.wide);
    });
}

// The calculator.

async function calculate(expression) {
    const response = await fetch('/api/calc', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ expression }),
    });
    return response.json();
}

let busy = false;

// Run a line, whether it was typed or clicked on, and show what it gives.
async function run(typed) {
    if (busy) return;
    busy = true;
    $('run').disabled = true;
    remember(typed);

    // `? name` is short for `help name`, as in rcalc.
    const expression = typed.replace(/^\?\s*/, 'help ').trim();
    const isHelp = /^(help|man|rhelp)(\s|$)/.test(expression);
    const entry = make('article', { class: 'line' });
    const typedLine = make('pre', { class: 'typed', dir: 'ltr' }, typed);
    const actions = make('div', { class: 'actions' });
    entry.append(make('div', { class: 'line-head' }, typedLine, actions));
    actions.append(action('edit', () => edit(typed)));
    $('welcome').hidden = true;
    $('output').append(entry);

    let shown;
    try {
        const answer = await calculate(expression);
        if (!answer.success) {
            shown = make('div', { class: 'wrong' });
            const label = make('strong', { 'data-text': 'error' }, Settings.text('error'));
            shown.append(label, make('pre', { dir: 'ltr', lang: 'en' }, answer.error));
        } else if (isHelp) {
            shown = make('pre', { class: 'help', dir: 'ltr', lang: 'en' });
            shown.append(...(expression === 'rhelp' ? topics(answer.result) : [answer.result]));
        } else if (answer.result) {
            const text = answer.result.replace(/^\n+|\n+$/g, '');
            shown = make('pre', { class: 'result', dir: 'ltr' }, text);
        }
        if (answer.success && answer.result) {
            actions.append(action('copy', (button) => copy(answer.result.trim(), button)));
        }
    } catch {
        shown = make('p', { class: 'wrong', 'data-text': 'offline' }, Settings.text('offline'));
    }
    if (shown) entry.append(shown);
    // A long text is read from its beginning.
    const output = $('output');
    output.scrollTop = entry.offsetTop - output.offsetTop - 12;

    busy = false;
    $('run').disabled = false;
    if (/config|display|epsilon|base/.test(expression)) showSettings();
}

function action(key, act) {
    const button = make('button', { type: 'button', class: 'quiet', 'data-text': key });
    button.textContent = Settings.text(key);
    button.addEventListener('click', () => act(button));
    return button;
}

function edit(text) {
    $('input').value = text;
    fit();
    $('input').focus();
}

async function copy(text, button) {
    try {
        await navigator.clipboard.writeText(text);
    } catch {
        return;
    }
    const say = (key) => {
        button.dataset.text = key;
        button.textContent = Settings.text(key);
    };
    say('copied');
    setTimeout(() => say('copy'), 1500);
}

// In the list of topics each one can be clicked on.
function topics(text) {
    return text.split(/^( {2}[a-z]+)(?= {2})/m).map((part) => {
        const name = /^ {2}([a-z]+)$/.exec(part)?.[1];
        if (!name) return part;
        const link = make('button', { type: 'button', class: 'link', 'data-run': `rhelp ${name}` }, name);
        const line = document.createDocumentFragment();
        line.append('  ', link);
        return line;
    });
}

// How numbers are shown.

async function showSettings() {
    try {
        const answer = await calculate('print config("mode"), config("display")');
        const [mode, places] = answer.result.split(' ');
        // The engine gives the long name, such as `fraction` for `frac`.
        const option = [...$('mode').options].find((option) => mode.startsWith(option.value));
        if (option) $('mode').value = option.value;
        // In octal the number begins with 0.
        const base = /^0[0-7]+$/.test(places) ? 8 : undefined;
        $('places').value = base ? parseInt(places, base) : Number(places);
    } catch {
        // The next line that is run tells that there is no answer.
    }
}

function setUpNumbers() {
    $('mode').addEventListener('change', () => run(`config("mode", "${$('mode').value}"),;`));
    $('places').addEventListener('change', () => {
        const places = Math.min(1000, Math.max(1, Math.round(Number($('places').value)) || 20));
        $('places').value = places;
        run(`config("display", ${places}),; epsilon(1e-${places}),;`);
    });
    showSettings();
}

// The lines that were run, kept between visits.

let lines = [];
let at = 0;

function remember(line) {
    if (lines.at(-1) !== line) lines.push(line);
    lines = lines.slice(-200);
    at = lines.length;
    Settings.write('lines', JSON.stringify(lines));
}

function recall(step) {
    const next = at + step;
    if (next < 0 || next > lines.length) return;
    at = next;
    edit(lines[at] ?? '');
}

// Names that complete what is being typed.

let known = [];
let chosen = -1;

function typedName() {
    const before = $('input').value.slice(0, $('input').selectionStart);
    return /(?<![\w"])[a-z_]\w+$/i.exec(before)?.[0] ?? '';
}

function suggest() {
    const word = typedName();
    const names = word ? known.filter((entry) => entry.name.startsWith(word) && entry.name !== word) : [];
    $('names').replaceChildren(
        ...names.slice(0, 7).map((entry, i) => {
            const option = make('li', { role: 'option', id: `name-${i}`, 'aria-selected': 'false' });
            option.append(make('code', {}, entry.usage), make('span', {}, entry.about));
            option.dataset.name = entry.name + (entry.usage.startsWith(`${entry.name}(`) ? '(' : ' ');
            option.addEventListener('pointerdown', (e) => {
                e.preventDefault();
                complete(option);
            });
            return option;
        })
    );
    choose(-1);
    $('names').hidden = names.length === 0;
    $('input').setAttribute('aria-expanded', names.length > 0);
}

function choose(index) {
    const options = $('names').children;
    chosen = options.length ? Math.max(-1, Math.min(index, options.length - 1)) : -1;
    [...options].forEach((option, i) => option.setAttribute('aria-selected', i === chosen));
    if (chosen < 0) $('input').removeAttribute('aria-activedescendant');
    else $('input').setAttribute('aria-activedescendant', `name-${chosen}`);
}

function complete(option) {
    const input = $('input');
    const end = input.selectionStart;
    input.setRangeText(option.dataset.name, end - typedName().length, end, 'end');
    closeNames();
}

function closeNames() {
    $('names').hidden = true;
    $('names').replaceChildren();
    $('input').setAttribute('aria-expanded', 'false');
    choose(-1);
}

// The input grows with its lines.
function fit() {
    const input = $('input');
    input.style.height = 'auto';
    input.style.height = `${input.scrollHeight + 2}px`;
}

function submit() {
    const line = $('input').value.trim();
    if (!line || busy) return;
    closeNames();
    edit('');
    run(line);
}

function pressed(e) {
    const input = $('input');
    const open = !$('names').hidden;
    if (e.isComposing) return;
    if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        if (open && chosen >= 0) complete($('names').children[chosen]);
        else submit();
    } else if (e.key === 'Tab' && open && !e.shiftKey) {
        e.preventDefault();
        complete($('names').children[Math.max(chosen, 0)]);
    } else if (e.key === 'Escape' && open) {
        e.preventDefault();
        closeNames();
    } else if (e.key === 'ArrowDown' && open) {
        e.preventDefault();
        choose(chosen + 1);
    } else if (e.key === 'ArrowUp' && open && chosen >= 0) {
        e.preventDefault();
        choose(chosen - 1);
    } else if (e.key === 'ArrowUp' && !input.value.slice(0, input.selectionStart).includes('\n')) {
        e.preventDefault();
        closeNames();
        recall(-1);
    } else if (e.key === 'ArrowDown' && !input.value.slice(input.selectionStart).includes('\n')) {
        e.preventDefault();
        recall(1);
    } else if (e.ctrlKey && e.key.toLowerCase() === 'l') {
        e.preventDefault();
        clear();
    }
}

function clear() {
    for (const line of document.querySelectorAll('.line')) line.remove();
    $('welcome').hidden = false;
    $('input').focus();
}

// The list of functions and commands.

async function setUpFunctions() {
    try {
        known = await (await fetch('/api/functions')).json();
    } catch {
        return;
    }
    $('list').append(
        ...known.map((entry) => {
            // What is not a word has to be in quotes.
            const name = /^\w+$/.test(entry.name) ? entry.name : `"${entry.name}"`;
            const button = make('button', { type: 'button', 'data-run': `rhelp ${name}` });
            button.append(make('code', {}, entry.usage), make('span', {}, entry.about));
            return make('li', {}, button);
        })
    );
    $('find').addEventListener('input', showFound);
    showFound();
}

function showFound() {
    const word = $('find').value.trim().toLowerCase();
    let count = 0;
    for (const item of $('list').children) {
        item.hidden = !item.textContent.toLowerCase().includes(word);
        count += item.hidden ? 0 : 1;
    }
    const text = count ? Settings.text('found').replace('{n}', count) : Settings.text('none');
    $('found').textContent = word ? text : '';
}

function start() {
    try {
        lines = JSON.parse(Settings.read('lines', '[]'));
        at = lines.length;
    } catch {
        lines = [];
    }
    setUpControls();
    translate();
    setUpNumbers();
    setUpFunctions();
    $('input').addEventListener('keydown', pressed);
    $('input').addEventListener('input', () => {
        fit();
        suggest();
    });
    $('input').addEventListener('blur', closeNames);
    $('form').addEventListener('submit', (e) => {
        e.preventDefault();
        submit();
    });
    $('clear').addEventListener('click', clear);
    document.addEventListener('click', (e) => {
        const line = e.target.closest('[data-run]');
        if (line) run(line.dataset.run);
    });
}

start();
