// rcalc Web REPL Application

class CalcREPL {
    constructor() {
        this.input = document.getElementById('input');
        this.output = document.getElementById('output');
        this.history = [];
        this.historyIndex = -1;

        this.setupEventListeners();
        this.showWelcome();
    }

    setupEventListeners() {
        this.input.addEventListener('keydown', (e) => this.handleKeydown(e));
        this.input.addEventListener('keyup', (e) => this.handleKeyup(e));
        document.addEventListener('click', (e) => {
            const line = e.target.closest('[data-run]');
            if (line) this.run(line.dataset.run);
        });
        const search = document.getElementById('help-form');
        search.addEventListener('submit', (e) => {
            e.preventDefault();
            const name = document.getElementById('help-name').value.trim();
            this.run(`${e.submitter ? e.submitter.value : 'rhelp'} ${name}`.trim());
        });
        this.input.focus();
    }

    handleKeydown(e) {
        if (e.key === 'Enter') {
            e.preventDefault();
            this.evaluate();
        } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            this.historyUp();
        } else if (e.key === 'ArrowDown') {
            e.preventDefault();
            this.historyDown();
        } else if (e.ctrlKey && e.key === 'l') {
            e.preventDefault();
            this.output.innerHTML = '';
        }
    }

    handleKeyup(e) {
        // Auto-height textarea-like behavior
        if (this.input.scrollHeight > 50) {
            this.input.style.height = this.input.scrollHeight + 'px';
        }
    }

    historyUp() {
        if (this.historyIndex < this.history.length - 1) {
            this.historyIndex++;
            this.input.value = this.history[this.history.length - 1 - this.historyIndex];
        }
    }

    historyDown() {
        if (this.historyIndex > 0) {
            this.historyIndex--;
            this.input.value = this.history[this.history.length - 1 - this.historyIndex];
        } else if (this.historyIndex === 0) {
            this.historyIndex = -1;
            this.input.value = '';
        }
    }

    evaluate() {
        const expr = this.input.value.trim();
        if (expr) this.run(expr);
    }

    // Run a line, whether it was typed or clicked on.
    run(typed) {
        this.history.push(typed);
        this.historyIndex = -1;
        this.addOutput(`<span class="output-expr">&gt; ${this.escapeHtml(typed)}</span>`);

        // `? name` is short for `help name`, as in rcalc.
        const expr = typed.replace(/^\?\s*/, 'help ').trim();
        const isHelp = /^(help|man|rhelp)(\s|$)/.test(expr);

        this.input.disabled = true;
        this.input.placeholder = 'Computing...';

        fetch('/api/calc', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ expression: expr }),
        })
            .then((response) => response.json())
            .then((data) => {
                if (!data.success) {
                    const text = this.escapeHtml(data.error);
                    this.addOutput(`<div class="output-error">Error: ${text}</div>`);
                } else if (isHelp) {
                    const text = this.withLinks(expr, this.escapeHtml(data.result));
                    const block = this.addOutput(`<div class="output-help">${text}</div>`);
                    // Read a long text from its beginning.
                    this.output.scrollTop = block.offsetTop - this.output.offsetTop;
                } else {
                    const text = this.escapeHtml(data.result);
                    this.addOutput(`<div class="output-result">${text}</div>`);
                }
            })
            .catch((error) => {
                const text = this.escapeHtml(error.message);
                this.addOutput(`<div class="output-error">Connection error: ${text}</div>`);
            })
            .finally(() => {
                this.input.disabled = false;
                this.input.placeholder =
                    'Enter expression (e.g., 2^100, sin(pi()/6), list(1,2,3))';
                this.input.value = '';
                this.input.focus({ preventScroll: true });
            });
    }

    // In the list of topics each one can be clicked on.
    withLinks(expr, text) {
        if (expr !== 'rhelp') return text;
        return text.replace(
            /^  ([a-z]+)(?=  )/gm,
            '  <button type="button" class="link" data-run="rhelp $1">$1</button>'
        );
    }

    showWelcome() {
        this.addOutput('<span style="color: #667eea; font-weight: 600;">rcalc Web REPL</span>');
        this.addOutput('');
        this.addOutput(
            '<span>Type <code>rhelp</code> for the topics of this port, <code>rhelp sin</code> for a function with examples, or <code>help sin</code> for the text of calc itself.</span>'
        );
        this.addOutput('');
        this.addOutput('<span style="color: #999; font-size: 12px;">Examples:</span>');
        this.addOutput('<span style="color: #999; font-size: 12px;">  2^256             - Big numbers (exact)</span>');
        this.addOutput('<span style="color: #999; font-size: 12px;">  1/3 * 3           - Exact rationals</span>');
        this.addOutput('<span style="color: #999; font-size: 12px;">  sin(pi()/6)       - Math functions</span>');
        this.addOutput('<span style="color: #999; font-size: 12px;">  list(1,2,3,4,5)   - Lists</span>');
        this.addOutput('');
    }

    addOutput(html) {
        const line = document.createElement('div');
        line.className = 'output-line';
        line.innerHTML = html;
        this.output.appendChild(line);
        this.output.scrollTop = this.output.scrollHeight;
        return line;
    }

    escapeHtml(text) {
        const map = {
            '&': '&amp;',
            '<': '&lt;',
            '>': '&gt;',
            '"': '&quot;',
            "'": '&#039;',
        };
        return text.replace(/[&<>"']/g, (m) => map[m]);
    }
}

// Initialize REPL when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    new CalcREPL();
});
