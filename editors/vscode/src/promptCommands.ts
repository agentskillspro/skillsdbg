import * as vscode from 'vscode';
import * as path from 'path';
import { cwdFor, runInTerminal, saveIfDirty, toUri } from './util';

type Binary = () => Promise<string | undefined>;

const LAST_CONTEXT = 'skillsdbg.lastPromptContext';

function resolvePrompt(arg?: unknown): vscode.Uri | undefined {
    const uri = toUri(arg) ?? vscode.window.activeTextEditor?.document.uri;
    if (!uri || uri.scheme !== 'file') {
        vscode.window.showErrorMessage('Open a .prompt.rtpl file first.');
        return undefined;
    }
    return uri;
}

async function askContext(context: vscode.ExtensionContext): Promise<string | undefined> {
    const value = await vscode.window.showInputBox({
        title: 'Template variables',
        prompt: 'JSON object with the template variables (leave empty for none)',
        placeHolder: '{"name": "World"}',
        value: context.workspaceState.get<string>(LAST_CONTEXT, ''),
        ignoreFocusOut: true,
        validateInput: (v) => {
            if (!v.trim()) {
                return undefined;
            }
            try {
                const parsed = JSON.parse(v);
                return parsed && typeof parsed === 'object' && !Array.isArray(parsed)
                    ? undefined
                    : 'Expected a JSON object';
            } catch (e) {
                return `Invalid JSON: ${e instanceof Error ? e.message : e}`;
            }
        },
    });
    if (value !== undefined) {
        await context.workspaceState.update(LAST_CONTEXT, value);
    }
    return value;
}

/** `skillsdbg prompt <subcommand> <file> [extra...]` in a terminal. */
async function runPrompt(
    binary: Binary,
    sub: string,
    file: vscode.Uri,
    extra: string[] = [],
    focus = false,
): Promise<void> {
    await saveIfDirty(file);
    const bin = await binary();
    if (!bin) {
        return;
    }
    await runInTerminal(bin, ['prompt', sub, file.fsPath, ...extra], {
        name: `prompt ${sub} ${path.basename(file.fsPath)}`,
        cwd: cwdFor(file.fsPath),
        focus,
    });
}

export function registerPromptCommands(context: vscode.ExtensionContext, binary: Binary): void {
    const withContext = (sub: string, focus = false) => async (arg?: unknown) => {
        const file = resolvePrompt(arg);
        if (!file) {
            return;
        }
        const ctx = await askContext(context);
        if (ctx === undefined) {
            return;
        }
        await runPrompt(binary, sub, file, ctx.trim() ? ['-c', ctx.trim()] : [], focus);
    };
    const plain = (sub: string) => async (arg?: unknown) => {
        const file = resolvePrompt(arg);
        if (file) {
            await runPrompt(binary, sub, file);
        }
    };
    // Code lenses from the language server call this with (uri, nodeId).
    const test = async (arg?: unknown, nodeId?: unknown) => {
        const file = resolvePrompt(arg);
        if (file) {
            await runPrompt(binary, 'test', file, typeof nodeId === 'string' && nodeId ? ['--node', nodeId] : []);
        }
    };

    context.subscriptions.push(
        vscode.commands.registerCommand('skillsdbg.prompt.run', withContext('run')),
        vscode.commands.registerCommand('skillsdbg.prompt.debug', withContext('debug', true)),
        vscode.commands.registerCommand('skillsdbg.prompt.render', withContext('render')),
        vscode.commands.registerCommand('skillsdbg.prompt.analyze', plain('analyze')),
        vscode.commands.registerCommand('skillsdbg.prompt.test', test),
        vscode.commands.registerCommand('skillsdbg.prompt.breakpoints', plain('breakpoints')),
        vscode.commands.registerCommand('skillsdbg.prompt.fix', plain('fix')),
        // Older command ids, still emitted by the language server's code lenses.
        vscode.commands.registerCommand('skillsdbg.runTests', test),
        vscode.commands.registerCommand('skillsdbg.analyze', plain('analyze')),
        vscode.commands.registerCommand('skillsdbg.render', withContext('render')),
    );
}
