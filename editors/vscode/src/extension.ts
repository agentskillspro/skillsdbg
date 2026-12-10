import * as vscode from 'vscode';
import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
} from 'vscode-languageclient/node';
import { requireBinary, resolveBinary, showInstallHelp } from './binary';
import { registerDebugger } from './debug';
import { PREVIEW_SCHEME, PreviewProvider } from './preview';
import { registerPromptCommands } from './promptCommands';
import { registerSkillCommands, SkillCodeLensProvider } from './skillCommands';
import { SkillsdbgTaskProvider } from './util';

let client: LanguageClient | undefined;

export async function activate(context: vscode.ExtensionContext): Promise<void> {
    const binary = () => requireBinary(context);

    const previews = new PreviewProvider(binary);
    context.subscriptions.push(
        previews,
        vscode.workspace.registerTextDocumentContentProvider(PREVIEW_SCHEME, previews),
        vscode.languages.registerCodeLensProvider(
            [{ language: 'skill' }, { scheme: 'file', pattern: '**/SKILL.md' }],
            new SkillCodeLensProvider(),
        ),
        vscode.tasks.registerTaskProvider('skillsdbg', new SkillsdbgTaskProvider(() => resolveBinary(context).path)),
        vscode.commands.registerCommand('skillsdbg.install', async () => {
            if (await showInstallHelp()) {
                await restartServer(context);
            }
        }),
        vscode.commands.registerCommand('skillsdbg.restartServer', () => restartServer(context)),
        vscode.workspace.onDidChangeConfiguration((e) => {
            if (e.affectsConfiguration('skillsdbg.path') || e.affectsConfiguration('skillsdbg.serverPath')) {
                void restartServer(context);
            }
        }),
    );

    registerSkillCommands(context, previews, binary);
    registerPromptCommands(context, binary);
    registerDebugger(context, binary);

    await startServer(context, true);
}

async function startServer(context: vscode.ExtensionContext, background: boolean): Promise<void> {
    const resolution = resolveBinary(context);
    if (!resolution.path) {
        const help = showInstallHelp(resolution).then((retry) => (retry ? startServer(context, false) : undefined));
        // At activation (background), don't block on the notification.
        if (!background) {
            await help;
        }
        return;
    }

    // No `transport`: the client then speaks stdio without appending `--stdio`,
    // so the server runs as exactly `skillsdbg lsp`.
    const serverOptions: ServerOptions = { command: resolution.path, args: ['lsp'] };
    const clientOptions: LanguageClientOptions = {
        documentSelector: [
            { scheme: 'file', language: 'skill' },
            { scheme: 'file', language: 'prompt' },
            // Also when SKILL.md is opened in plain Markdown mode.
            { scheme: 'file', pattern: '**/SKILL.md' },
            { scheme: 'file', pattern: '**/*.prompt.rtpl' },
        ],
        synchronize: {
            fileEvents: [
                vscode.workspace.createFileSystemWatcher('**/SKILL.md'),
                vscode.workspace.createFileSystemWatcher('**/*.prompt.rtpl'),
            ],
        },
    };

    client = new LanguageClient('skillsdbg', 'skillsdbg', serverOptions, clientOptions);
    try {
        await client.start();
    } catch (e) {
        vscode.window.showErrorMessage(
            `skillsdbg language server failed to start (${resolution.path} lsp): ${e instanceof Error ? e.message : e}`,
        );
    }
}

async function restartServer(context: vscode.ExtensionContext): Promise<void> {
    if (client) {
        const old = client;
        client = undefined;
        try {
            await old.stop();
        } catch {
            // already stopped
        }
    }
    await startServer(context, false);
}

export function deactivate(): Thenable<void> | undefined {
    return client?.stop();
}
