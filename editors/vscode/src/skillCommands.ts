import * as vscode from 'vscode';
import * as path from 'path';
import { PreviewProvider, skillName, sourceOfPreview, PREVIEW_SCHEME } from './preview';
import { cwdFor, runInTerminal, saveIfDirty, toUri } from './util';

type Binary = () => Promise<string | undefined>;

const LAST_ARGS = 'skillsdbg.lastArgs';

/**
 * Work out which SKILL.md a command is about: the argument it was invoked with
 * (explorer, editor title, code lens), the active editor, or a quick pick.
 */
export async function resolveSkill(arg?: unknown): Promise<vscode.Uri | undefined> {
    let uri = toUri(arg) ?? vscode.window.activeTextEditor?.document.uri;

    if (uri?.scheme === PREVIEW_SCHEME) {
        const source = sourceOfPreview(uri);
        uri = source ? vscode.Uri.file(source) : undefined;
    }
    if (uri?.scheme === 'file') {
        try {
            const stat = await vscode.workspace.fs.stat(uri);
            if (stat.type & vscode.FileType.Directory) {
                const inside = vscode.Uri.joinPath(uri, 'SKILL.md');
                await vscode.workspace.fs.stat(inside);
                return inside;
            }
        } catch {
            // not a skill directory; fall through
        }
        if (path.basename(uri.fsPath) === 'SKILL.md' || toUri(arg)) {
            return uri;
        }
    }

    const found = await vscode.workspace.findFiles('**/SKILL.md', '**/node_modules/**', 500);
    if (found.length === 0) {
        vscode.window.showInformationMessage(
            'No SKILL.md here. Open one, or put skills in .claude/skills/<name>/SKILL.md.',
        );
        return undefined;
    }
    if (found.length === 1) {
        return found[0];
    }
    const pick = await vscode.window.showQuickPick(
        found
            .map((u) => ({
                label: skillName(u.fsPath),
                description: vscode.workspace.asRelativePath(u),
                uri: u,
            }))
            .sort((a, b) => a.label.localeCompare(b.label)),
        { placeHolder: 'Which skill?', matchOnDescription: true },
    );
    return pick?.uri;
}

/**
 * Ask for the arguments, prefilled with what was used last time for this skill.
 * Returns the string exactly as typed; the CLI splits it (`--args`) the way the
 * agent does, so there is one parser, not two.
 */
async function askArgs(context: vscode.ExtensionContext, skill: vscode.Uri): Promise<string | undefined> {
    const remembered = context.workspaceState.get<Record<string, string>>(LAST_ARGS, {});
    const name = skillName(skill.fsPath);
    const value = await vscode.window.showInputBox({
        title: `Arguments for /${name}`,
        prompt: `What you'd type after /${name}. Fills $ARGUMENTS, $ARGUMENTS[N] and $N. Leave empty for none.`,
        placeHolder: 'e.g. fix the login bug',
        value: remembered[skill.fsPath] ?? '',
        ignoreFocusOut: true,
    });
    if (value === undefined) {
        return undefined;
    }
    await context.workspaceState.update(LAST_ARGS, { ...remembered, [skill.fsPath]: value });
    return value;
}

export async function confirmExec(skill: string): Promise<boolean> {
    const run = 'Run commands';
    const choice = await vscode.window.showWarningMessage(
        `Run the shell commands in /${skillName(skill)}?`,
        {
            modal: true,
            detail:
                'With --exec, every !`command` in this skill runs on your machine, as you, ' +
                'exactly as the agent would run it. Only do this for skills you trust.\n\n' +
                'While this preview is open, the commands run again each time you save the skill.',
        },
        run,
    );
    return choice === run;
}

export function registerSkillCommands(
    context: vscode.ExtensionContext,
    previews: PreviewProvider,
    binary: Binary,
): void {
    const show = async (arg: unknown, exec: boolean) => {
        const skill = await resolveSkill(arg);
        if (!skill) {
            return;
        }
        await saveIfDirty(skill);
        const args = await askArgs(context, skill);
        if (args === undefined || (exec && !(await confirmExec(skill.fsPath)))) {
            return;
        }
        if (!(await binary())) {
            return;
        }
        await previews.open(skill.fsPath, args, exec);
    };

    const terminalCommand = (sub: 'step' | 'share', label: string, focus: boolean) => async (arg?: unknown) => {
        const skill = await resolveSkill(arg);
        if (!skill) {
            return;
        }
        await saveIfDirty(skill);
        const args = await askArgs(context, skill);
        if (args === undefined) {
            return;
        }
        const bin = await binary();
        if (!bin) {
            return;
        }
        // `--args=` so a value starting with `-` isn't read as a flag.
        await runInTerminal(bin, [sub, skill.fsPath, ...(args.length > 0 ? [`--args=${args}`] : [])], {
            name: `${label} /${skillName(skill.fsPath)}`,
            cwd: cwdFor(skill.fsPath),
            focus,
        });
    };

    context.subscriptions.push(
        vscode.commands.registerCommand('skillsdbg.show', (arg?: unknown) => show(arg, false)),
        vscode.commands.registerCommand('skillsdbg.showExec', (arg?: unknown) => show(arg, true)),
        vscode.commands.registerCommand('skillsdbg.refreshPreview', (arg?: unknown) => previews.refresh(toUri(arg))),
        vscode.commands.registerCommand('skillsdbg.openSource', async (arg?: unknown) => {
            const uri = toUri(arg) ?? vscode.window.activeTextEditor?.document.uri;
            const source = uri && sourceOfPreview(uri);
            if (source) {
                await vscode.window.showTextDocument(vscode.Uri.file(source), { viewColumn: vscode.ViewColumn.One });
            }
        }),
        vscode.commands.registerCommand('skillsdbg.step', terminalCommand('step', 'step', true)),
        vscode.commands.registerCommand('skillsdbg.share', terminalCommand('share', 'share', false)),
        vscode.commands.registerCommand('skillsdbg.check', async () => {
            const bin = await binary();
            if (!bin) {
                return;
            }
            await vscode.workspace.saveAll(false);
            const folder =
                (vscode.window.activeTextEditor &&
                    vscode.workspace.getWorkspaceFolder(vscode.window.activeTextEditor.document.uri)) ??
                vscode.workspace.workspaceFolders?.[0];
            await runInTerminal(bin, ['check'], {
                name: 'check skills',
                cwd: folder?.uri.fsPath ?? process.cwd(),
                focus: false,
            });
        }),
        vscode.commands.registerCommand('skillsdbg.debugSkill', async (arg?: unknown) => {
            const skill = await resolveSkill(arg);
            if (!skill) {
                return;
            }
            await saveIfDirty(skill);
            const args = await askArgs(context, skill);
            if (args === undefined) {
                return;
            }
            await vscode.debug.startDebugging(vscode.workspace.getWorkspaceFolder(skill), {
                type: 'skillsdbg',
                request: 'launch',
                name: `Step through /${skillName(skill.fsPath)}`,
                skill: skill.fsPath,
                args,
                exec: false,
                stopOnEntry: true,
            });
        }),
    );
}

/** "Show what the agent receives | Step | Debug | Share" above every SKILL.md. */
export class SkillCodeLensProvider implements vscode.CodeLensProvider {
    private readonly changed = new vscode.EventEmitter<void>();
    readonly onDidChangeCodeLenses = this.changed.event;

    constructor() {
        vscode.workspace.onDidChangeConfiguration((e) => {
            if (e.affectsConfiguration('skillsdbg.codeLens')) {
                this.changed.fire();
            }
        });
    }

    provideCodeLenses(doc: vscode.TextDocument): vscode.CodeLens[] {
        if (
            !vscode.workspace.getConfiguration('skillsdbg').get<boolean>('codeLens.enabled', true) ||
            path.basename(doc.uri.fsPath) !== 'SKILL.md'
        ) {
            return [];
        }
        const top = new vscode.Range(0, 0, 0, 0);
        return [
            new vscode.CodeLens(top, { title: '$(eye) Show what the agent receives', command: 'skillsdbg.show', arguments: [doc.uri] }),
            new vscode.CodeLens(top, { title: 'Step', command: 'skillsdbg.step', arguments: [doc.uri] }),
            new vscode.CodeLens(top, { title: 'Debug', command: 'skillsdbg.debugSkill', arguments: [doc.uri] }),
            new vscode.CodeLens(top, { title: 'Share', command: 'skillsdbg.share', arguments: [doc.uri] }),
        ];
    }
}
