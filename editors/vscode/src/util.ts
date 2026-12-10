import * as vscode from 'vscode';
import * as path from 'path';

export function cwdFor(file: string): string {
    const folder = vscode.workspace.getWorkspaceFolder(vscode.Uri.file(file));
    return folder ? folder.uri.fsPath : path.dirname(file);
}

/** Turn a command argument (Uri, URI string, or path) into a file Uri. */
export function toUri(arg: unknown): vscode.Uri | undefined {
    if (arg instanceof vscode.Uri) {
        return arg;
    }
    if (typeof arg === 'string' && arg.length > 0) {
        return /^[a-zA-Z][\w+.-]+:/.test(arg) && !/^[a-zA-Z]:[\\/]/.test(arg)
            ? vscode.Uri.parse(arg)
            : vscode.Uri.file(arg);
    }
    return undefined;
}

/** Save the document for `file` if it has unsaved edits, so the CLI sees them. */
export async function saveIfDirty(file: vscode.Uri): Promise<void> {
    const doc = vscode.workspace.textDocuments.find((d) => d.uri.toString() === file.toString());
    if (doc?.isDirty) {
        await doc.save();
    }
}

/**
 * Run `skillsdbg <args>` in an integrated terminal (as a task, so output stays
 * after it exits and there's no shell quoting to get wrong).
 */
export async function runInTerminal(
    binary: string,
    args: string[],
    opts: { name: string; cwd: string; focus?: boolean },
): Promise<void> {
    const [command, ...rest] = args;
    const definition: vscode.TaskDefinition = { type: 'skillsdbg', command, args: rest };
    const folder = vscode.workspace.getWorkspaceFolder(vscode.Uri.file(opts.cwd))
        ?? vscode.workspace.workspaceFolders?.[0];

    if (!folder) {
        // Tasks need a workspace; fall back to a plain terminal.
        const terminal = vscode.window.createTerminal({
            name: opts.name,
            shellPath: binary,
            shellArgs: args,
            cwd: opts.cwd,
        });
        terminal.show(!opts.focus);
        return;
    }

    const task = new vscode.Task(
        definition,
        folder,
        opts.name,
        'skillsdbg',
        new vscode.ProcessExecution(binary, args, { cwd: opts.cwd }),
    );
    task.presentationOptions = {
        reveal: vscode.TaskRevealKind.Always,
        focus: opts.focus ?? false,
        panel: vscode.TaskPanelKind.Dedicated,
        clear: true,
        showReuseMessage: true,
    };
    await vscode.tasks.executeTask(task);
}

/** Resolves tasks.json entries like { "type": "skillsdbg", "command": "check" }. */
export class SkillsdbgTaskProvider implements vscode.TaskProvider {
    constructor(private readonly binary: () => string | undefined) {}

    provideTasks(): vscode.Task[] {
        return [];
    }

    resolveTask(task: vscode.Task): vscode.Task | undefined {
        const bin = this.binary();
        const def = task.definition as { command?: string; args?: string[] };
        if (!bin || !def.command) {
            return undefined;
        }
        const scope = task.scope ?? vscode.TaskScope.Workspace;
        return new vscode.Task(
            task.definition,
            scope,
            task.name,
            'skillsdbg',
            new vscode.ProcessExecution(bin, [def.command, ...(def.args ?? [])]),
        );
    }
}
