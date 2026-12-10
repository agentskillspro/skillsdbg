import * as vscode from 'vscode';
import * as cp from 'child_process';
import * as path from 'path';
import { cwdFor } from './util';

export const PREVIEW_SCHEME = 'skillsdbg-preview';

/** One !`command` in a trace. `status` is not_run, ran, timed_out or failed. */
export interface TraceCommand {
    line?: number;
    command?: string;
    status?: string;
    exit?: number;
    ms?: number;
    error?: string;
    /** stdout and stderr together, as the model reads them. */
    output?: string;
    /** This command is why the skill aborts (it failed, or the permission check stopped it). */
    aborts?: boolean;
    /** The permission check's answer: allowed, not_allowed, denied or ask. */
    permission?: { verdict?: string; subcommand?: string; rule?: string };
    /** Traces from skillsdbg before 0.1 had separate streams. */
    stdout?: string;
    stderr?: string;
}

/** The parts of `skillsdbg show --json` (format skillsdbg.trace/v1) we read. */
export interface Trace {
    format?: string;
    skill?: { name?: string; path?: string };
    output?: { text?: string; chars?: number; tokens?: number };
    commands?: TraceCommand[];
    /** Set when a command failed: the agent stops and the model never sees `output`. */
    aborted?: string;
    diagnostics?: Array<{ severity?: string; message?: string }>;
}

const TRACE_FORMAT_PREFIX = 'skillsdbg.trace/';

/** Process timeout: the CLI gives each !`command` up to 120 s with --exec. */
const SHOW_TIMEOUT_EXEC_MS = 150_000;
const SHOW_TIMEOUT_DRY_MS = 30_000;

interface Preview {
    source: string;
    exec: boolean;
    /** The argument string exactly as typed after /name. */
    args: string;
    trace?: Trace;
    error?: string;
}

export function skillName(source: string): string {
    return path.basename(path.dirname(source)) || 'skill';
}

export function previewUri(source: string, exec: boolean): vscode.Uri {
    // The .md suffix makes VS Code open it as Markdown without a language
    // switch (which would fire close/open events and drop our state).
    const label = `${skillName(source)} · what the agent receives${exec ? ' (commands run)' : ''}.md`;
    return vscode.Uri.from({
        scheme: PREVIEW_SCHEME,
        path: `/${label}`,
        query: new URLSearchParams({ source, exec: exec ? '1' : '0' }).toString(),
    });
}

export function sourceOfPreview(uri: vscode.Uri): string | undefined {
    if (uri.scheme !== PREVIEW_SCHEME) {
        return undefined;
    }
    return new URLSearchParams(uri.query).get('source') ?? undefined;
}

/**
 * `skillsdbg show <SKILL.md> --json [--exec] [--args=<raw>]`. The argument
 * string goes to the CLI exactly as typed, so it is split the way the agent
 * splits it. (`--args=` keeps a value starting with `-` from reading as a flag.)
 */
export function showArgs(source: string, args: string, exec: boolean): string[] {
    return ['show', source, '--json', ...(exec ? ['--exec'] : []), ...(args.length > 0 ? [`--args=${args}`] : [])];
}

/** Parse `show --json` output; throws a readable error if it isn't a trace. */
export function parseTrace(stdout: string): Trace | undefined {
    const text = stdout.trim();
    if (!text.startsWith('{')) {
        return undefined;
    }
    let trace: Trace;
    try {
        trace = JSON.parse(text) as Trace;
    } catch {
        return undefined;
    }
    if (trace.format !== `${TRACE_FORMAT_PREFIX}v1`) {
        throw new Error(
            `skillsdbg printed JSON in an unknown format (${JSON.stringify(trace.format ?? null)}); ` +
                `expected ${TRACE_FORMAT_PREFIX}v1. Update the skillsdbg CLI and this extension to matching versions.`,
        );
    }
    if (!trace.output || typeof trace.output.text !== 'string') {
        throw new Error(`skillsdbg printed a ${trace.format} trace with no output text.`);
    }
    return trace;
}

function runShow(binary: string, source: string, args: string, exec: boolean): Promise<Trace> {
    const timeout = exec ? SHOW_TIMEOUT_EXEC_MS : SHOW_TIMEOUT_DRY_MS;
    return new Promise((resolve, reject) => {
        cp.execFile(
            binary,
            showArgs(source, args, exec),
            { cwd: cwdFor(source), maxBuffer: 64 * 1024 * 1024, timeout, windowsHide: true },
            (err, stdout, stderr) => {
                // An aborted run, or a skill with errors, exits non-zero and
                // still prints the full trace: that is a result, not a failure.
                try {
                    const trace = parseTrace(stdout);
                    if (trace) {
                        resolve(trace);
                        return;
                    }
                } catch (e) {
                    reject(e);
                    return;
                }
                if (err && (err as { killed?: boolean }).killed) {
                    reject(new Error(`skillsdbg show did not finish within ${timeout / 1000} s`));
                    return;
                }
                const detail = (stderr || stdout || (err ? err.message : '')).trim();
                reject(new Error(detail || 'skillsdbg show printed no trace'));
            },
        );
    });
}

/** The command that made the run abort. */
export function failingCommand(trace: Trace): TraceCommand | undefined {
    const commands = trace.commands ?? [];
    const flagged = commands.find((c) => c.aborts);
    if (flagged) {
        return flagged;
    }
    const failed = (c: TraceCommand) =>
        c.status === 'timed_out' || c.status === 'failed' || (c.status === 'ran' && c.exit !== 0);
    // The CLI names it: Shell command failed for pattern "<command>" (...).
    return (
        commands.find((c) => failed(c) && !!c.command && !!trace.aborted?.includes(`"${c.command}"`)) ??
        commands.find(failed)
    );
}

/** A Markdown code fence that `text` can't close early. */
function fenced(text: string): string {
    const longest = Math.max(2, ...(text.match(/`+/g) ?? []).map((r) => r.length));
    const fence = '`'.repeat(longest + 1);
    return `${fence}text\n${text.replace(/\n$/, '')}\n${fence}`;
}

/** What the preview shows for a trace: the text, or an abort banner over the partial text. */
export function renderPreview(trace: Trace): string {
    const text = trace.output?.text ?? '';
    if (!trace.aborted) {
        return text;
    }
    const quote = (s: string) =>
        s
            .split('\n')
            .map((l) => (l ? `> ${l}` : '>'))
            .join('\n');
    const lines = [
        `**The agent would abort this skill: ${trace.aborted.replace(/\.$/, '')}. The model never sees this text.**`,
    ];
    const cmd = failingCommand(trace);
    if (cmd) {
        const where = [
            cmd.line ? `line ${cmd.line}` : undefined,
            cmd.status === 'ran' ? `exit ${cmd.exit}` : cmd.status?.replace('_', ' '),
        ]
            .filter(Boolean)
            .join(', ');
        const [first, ...more] = (cmd.command ?? '').trim().split(/\r?\n/);
        const shown = `${first}${more.length ? ' ...' : ''}`.replace(/`/g, "'");
        lines.push('', `Command output (\`${shown}\`${where ? `, ${where}` : ''}):`, '');
        if (cmd.status === 'not_run' && cmd.permission?.verdict && cmd.permission.verdict !== 'allowed') {
            const why = cmd.permission.rule
                ? `matched ${cmd.permission.rule}`
                : `\`${cmd.permission.subcommand ?? ''}\` isn't pre-approved in allowed-tools`;
            lines.push(`Stopped by the permission check before it ran: ${why}.`);
        } else {
            const out = cmd.output ?? [cmd.stdout, cmd.stderr].filter((s) => s && s.trim()).join('\n');
            lines.push(fenced(out ? out : '(no output)'));
        }
        if (cmd.error) {
            lines.push('', `Error: ${cmd.error}`);
        }
    }
    return [quote(lines.join('\n')), '', '---', '', '## Partial text (not delivered)', '', text].join('\n');
}

export class PreviewProvider implements vscode.TextDocumentContentProvider, vscode.Disposable {
    private readonly changed = new vscode.EventEmitter<vscode.Uri>();
    readonly onDidChange = this.changed.event;
    private readonly previews = new Map<string, Preview>();
    private readonly status: vscode.StatusBarItem;
    private readonly disposables: vscode.Disposable[] = [];

    constructor(private readonly binary: () => Promise<string | undefined>) {
        this.status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
        this.status.name = 'skillsdbg';
        this.status.command = 'workbench.actions.view.problems';
        this.disposables.push(
            this.status,
            this.changed,
            vscode.workspace.onDidSaveTextDocument((doc) => this.onSaved(doc)),
            vscode.workspace.onDidCloseTextDocument((doc) => {
                if (doc.uri.scheme === PREVIEW_SCHEME) {
                    this.previews.delete(doc.uri.toString());
                    this.updateStatus();
                }
            }),
            vscode.window.onDidChangeActiveTextEditor(() => this.updateStatus()),
        );
    }

    /** Open (or re-render with new arguments) the preview for a skill. */
    async open(source: string, args: string, exec: boolean): Promise<void> {
        const uri = previewUri(source, exec);
        const key = uri.toString();
        const existing = this.previews.get(key);
        this.previews.set(key, { source, exec, args });
        if (existing) {
            this.changed.fire(uri);
        }
        const doc = await vscode.workspace.openTextDocument(uri);
        await vscode.window.showTextDocument(doc, {
            viewColumn: vscode.ViewColumn.Beside,
            preview: false,
            preserveFocus: true,
        });
        const p = this.previews.get(key);
        if (p?.error) {
            vscode.window.showErrorMessage(`skillsdbg couldn't render ${skillName(source)}: ${firstLine(p.error)}`);
        } else if (p?.trace?.aborted) {
            vscode.window.showWarningMessage(
                `The agent would abort /${p.trace.skill?.name ?? skillName(source)}: ${p.trace.aborted}. The model never sees this text.`,
            );
        }
    }

    refresh(uri?: vscode.Uri): void {
        const target = uri ?? vscode.window.activeTextEditor?.document.uri;
        if (target && this.previews.has(target.toString())) {
            this.changed.fire(target);
        }
    }

    async provideTextDocumentContent(uri: vscode.Uri): Promise<string> {
        const key = uri.toString();
        let p = this.previews.get(key);
        if (!p) {
            // Reopened after a reload: we know the file, not the arguments.
            // Never re-run commands without asking.
            const source = sourceOfPreview(uri);
            if (!source) {
                return '';
            }
            p = { source, exec: false, args: '' };
            this.previews.set(key, p);
        }
        const bin = await this.binary();
        if (!bin) {
            p.error = 'skillsdbg CLI not found';
            return '<!-- skillsdbg CLI not found. Run "skillsdbg: Install the skillsdbg CLI". -->\n';
        }
        try {
            p.trace = await vscode.window.withProgress(
                { location: vscode.ProgressLocation.Window, title: `skillsdbg: rendering ${skillName(p.source)}` },
                () => runShow(bin, p!.source, p!.args, p!.exec),
            );
            p.error = undefined;
            this.updateStatus();
            return renderPreview(p.trace);
        } catch (e) {
            p.error = e instanceof Error ? e.message : String(e);
            p.trace = undefined;
            this.updateStatus();
            return `<!-- skillsdbg show failed:\n${p.error.replace(/-->/g, '--&gt;')}\n-->\n`;
        }
    }

    private onSaved(doc: vscode.TextDocument): void {
        if (!vscode.workspace.getConfiguration('skillsdbg').get<boolean>('preview.refreshOnSave', true)) {
            return;
        }
        const saved = doc.uri.fsPath;
        for (const [key, p] of this.previews) {
            const dir = path.dirname(p.source) + path.sep;
            if (saved === p.source || saved.startsWith(dir)) {
                this.changed.fire(vscode.Uri.parse(key));
            }
        }
    }

    private updateStatus(): void {
        const uri = vscode.window.activeTextEditor?.document.uri;
        let p: Preview | undefined;
        if (uri?.scheme === PREVIEW_SCHEME) {
            p = this.previews.get(uri.toString());
        } else if (uri?.scheme === 'file') {
            p = [...this.previews.values()].find((x) => x.source === uri.fsPath && x.trace);
        }
        if (!p) {
            this.status.hide();
            return;
        }
        if (p.error || !p.trace) {
            this.status.text = '$(error) skillsdbg: render failed';
            this.status.tooltip = p.error;
            this.status.show();
            return;
        }
        if (p.trace.aborted) {
            this.status.text = '$(error) skillsdbg: agent would abort';
            this.status.tooltip = `${p.trace.aborted}\nThe model never sees this text.`;
            this.status.show();
            return;
        }
        const out = p.trace.output ?? {};
        const issues = p.trace.diagnostics?.length ?? 0;
        const parts = [`$(eye) ${fmt(out.tokens)} tokens`];
        if (issues > 0) {
            parts.push(`${issues} issue${issues === 1 ? '' : 's'}`);
        }
        this.status.text = parts.join(' · ');
        this.status.tooltip =
            `What the agent receives for /${p.trace.skill?.name ?? skillName(p.source)}` +
            (p.args.length ? ` ${p.args}` : '') +
            `\n${fmt(out.tokens)} tokens, ${fmt(out.chars)} characters` +
            (issues ? `\n${issues} issue${issues === 1 ? '' : 's'} (click for Problems)` : '');
        this.status.show();
    }

    dispose(): void {
        this.disposables.forEach((d) => d.dispose());
    }
}

function fmt(n: number | undefined): string {
    return typeof n === 'number' ? n.toLocaleString('en-US') : '?';
}

function firstLine(s: string): string {
    return s.split(/\r?\n/).find((l) => l.trim()) ?? s;
}
