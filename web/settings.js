// Colours, language and width. This runs before the page is drawn, so that it
// does not change before the reader's eyes. `LANGUAGES` comes from lang.json.

const Settings = {
    read(name, otherwise) {
        try {
            return localStorage.getItem(`rcalc-${name}`) ?? otherwise;
        } catch {
            return otherwise;
        }
    },

    write(name, value) {
        try {
            localStorage.setItem(`rcalc-${name}`, value);
        } catch {
            // The choice then lasts as long as the page.
        }
    },

    system: matchMedia('(prefers-color-scheme: dark)'),

    setTheme(choice) {
        this.theme = ['light', 'dark'].includes(choice) ? choice : 'system';
        const dark = this.theme === 'system' ? this.system.matches : this.theme === 'dark';
        document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    },

    setWide(wide) {
        this.wide = wide;
        document.documentElement.classList.toggle('wide', wide);
    },

    setLanguage(language) {
        this.language = language in LANGUAGES ? language : 'en';
        document.documentElement.lang = this.language;
        document.documentElement.dir = LANGUAGES[this.language].dir;
    },

    // A text of the page in the language chosen.
    text(key) {
        return LANGUAGES[this.language][key] ?? LANGUAGES.en[key] ?? key;
    },

    // The first language of the browser that the page has.
    preferred() {
        const wanted = navigator.languages.map((language) => language.slice(0, 2).toLowerCase());
        // `iw` is an old name for Hebrew.
        return wanted.map((l) => (l === 'iw' ? 'he' : l)).find((l) => l in LANGUAGES) ?? 'en';
    },
};

Settings.setTheme(Settings.read('theme', 'system'));
Settings.setWide(Settings.read('wide', 'no') === 'yes');
Settings.setLanguage(Settings.read('language', Settings.preferred()));
Settings.system.addEventListener('change', () => Settings.setTheme(Settings.theme));
