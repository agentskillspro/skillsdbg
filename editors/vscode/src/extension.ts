import * as vscode from 'vscode';
import * as path from 'path';
import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
    TransportKind,
} from 'vscode-languageclient/node';

let client: LanguageClient | undefined;

export async function activate(context: vscode.ExtensionContext) {
    console.log('PromptDbg extension activating...');

    // Start the language server
    await startLanguageServer(context);

    // Register commands
    registerCommands(context);

    // Register debug adapter
    registerDebugAdapter(context);

    console.log('PromptDbg extension activated');
}

async function startLanguageServer(context: vscode.ExtensionContext) {
    const config = vscode.workspace.getConfiguration('promptdbg');
    let serverPath = config.get<string>('serverPath');

    // Use bundled server if no custom path
    if (!serverPath) {
        // Look for the server binary in various locations
        const possiblePaths = [
            path.join(context.extensionPath, 'bin', 'promptdbg-lsp'),
            path.join(context.extensionPath, '..', '..', 'target', 'release', 'promptdbg'),
            path.join(context.extensionPath, '..', '..', 'target', 'debug', 'promptdbg'),
        ];

        for (const p of possiblePaths) {
            try {
                await vscode.workspace.fs.stat(vscode.Uri.file(p));
                serverPath = p;
                break;
            } catch {
                // File doesn't exist, try next
            }
        }
    }

    if (!serverPath) {
        vscode.window.showWarningMessage(
            'PromptDbg LSP server not found. Some features may not work. ' +
            'Please build the server or set promptdbg.serverPath in settings.'
        );
        return;
    }

    const serverOptions: ServerOptions = {
        run: {
            command: serverPath,
            args: ['lsp'],
            transport: TransportKind.stdio,
        },
        debug: {
            command: serverPath,
            args: ['lsp', '--verbose'],
            transport: TransportKind.stdio,
        },
    };

    const clientOptions: LanguageClientOptions = {
        documentSelector: [
            { scheme: 'file', language: 'prompt' },
            { scheme: 'file', pattern: '**/*.prompt.rtpl' },
            { scheme: 'file', pattern: '**/SKILL.md' },
        ],
        synchronize: {
            fileEvents: [
                vscode.workspace.createFileSystemWatcher('**/*.prompt.rtpl'),
                vscode.workspace.createFileSystemWatcher('**/SKILL.md'),
            ],
        },
    };

    client = new LanguageClient(
        'promptdbg',
        'PromptDbg Language Server',
        serverOptions,
        clientOptions
    );

    await client.start();
}

function registerCommands(context: vscode.ExtensionContext) {
    // Debug command
    context.subscriptions.push(
        vscode.commands.registerCommand('promptdbg.debug', async (uri?: string) => {
            const fileUri = uri
                ? vscode.Uri.parse(uri)
                : vscode.window.activeTextEditor?.document.uri;

            if (!fileUri) {
                vscode.window.showErrorMessage('No prompt file selected');
                return;
            }

            vscode.debug.startDebugging(undefined, {
                type: 'promptdbg',
                request: 'launch',
                name: 'Debug Prompt',
                program: fileUri.fsPath,
                stopOnEntry: true,
            });
        })
    );

    // Run tests command
    context.subscriptions.push(
        vscode.commands.registerCommand('promptdbg.runTests', async (uri?: string, ruleId?: string) => {
            const fileUri = uri
                ? vscode.Uri.parse(uri)
                : vscode.window.activeTextEditor?.document.uri;

            if (!fileUri) {
                vscode.window.showErrorMessage('No prompt file selected');
                return;
            }

            const terminal = vscode.window.createTerminal('PromptDbg Tests');
            const args = ruleId ? `--rule "${ruleId}"` : '';
            terminal.sendText(`promptdbg test "${fileUri.fsPath}" ${args}`);
            terminal.show();
        })
    );

    // Analyze command
    context.subscriptions.push(
        vscode.commands.registerCommand('promptdbg.analyze', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) {
                vscode.window.showErrorMessage('No active editor');
                return;
            }

            const terminal = vscode.window.createTerminal('PromptDbg Analyze');
            terminal.sendText(`promptdbg analyze "${editor.document.uri.fsPath}"`);
            terminal.show();
        })
    );

    // Render command
    context.subscriptions.push(
        vscode.commands.registerCommand('promptdbg.render', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) {
                vscode.window.showErrorMessage('No active editor');
                return;
            }

            const contextInput = await vscode.window.showInputBox({
                prompt: 'Enter JSON context (or leave empty)',
                placeHolder: '{"name": "World"}',
            });

            const terminal = vscode.window.createTerminal('PromptDbg Render');
            const contextArg = contextInput ? `-c '${contextInput}'` : '';
            terminal.sendText(`promptdbg render "${editor.document.uri.fsPath}" ${contextArg}`);
            terminal.show();
        })
    );

    // Debug Skill command
    context.subscriptions.push(
        vscode.commands.registerCommand('promptdbg.debugSkill', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) {
                vscode.window.showErrorMessage('No active editor');
                return;
            }

            const skillArgs = await vscode.window.showInputBox({
                prompt: 'Enter skill arguments ($ARGUMENTS)',
                placeHolder: 'search query',
            });

            vscode.debug.startDebugging(undefined, {
                type: 'promptdbg',
                request: 'launch',
                name: 'Debug Skill',
                program: editor.document.uri.fsPath,
                skillArgs: skillArgs || '',
                templateOnly: true,
                stopOnEntry: true,
            });
        })
    );
}

function registerDebugAdapter(context: vscode.ExtensionContext) {
    // Register debug configuration provider
    context.subscriptions.push(
        vscode.debug.registerDebugConfigurationProvider('promptdbg', {
            resolveDebugConfiguration(
                _folder: vscode.WorkspaceFolder | undefined,
                config: vscode.DebugConfiguration,
                _token?: vscode.CancellationToken
            ): vscode.ProviderResult<vscode.DebugConfiguration> {
                // If no config, create a default one
                if (!config.type && !config.request && !config.name) {
                    const editor = vscode.window.activeTextEditor;
                    if (editor && editor.document.languageId === 'prompt') {
                        config.type = 'promptdbg';
                        config.name = 'Debug Prompt';
                        config.request = 'launch';
                        config.program = '${file}';
                        config.stopOnEntry = true;
                    }
                }

                // Ensure program is set
                if (!config.program) {
                    return vscode.window.showInformationMessage(
                        'Cannot find a prompt file to debug'
                    ).then(_ => undefined);
                }

                return config;
            },
        })
    );

    // Register debug adapter descriptor factory
    context.subscriptions.push(
        vscode.debug.registerDebugAdapterDescriptorFactory('promptdbg', {
            createDebugAdapterDescriptor(
                _session: vscode.DebugSession,
                _executable: vscode.DebugAdapterExecutable | undefined
            ): vscode.ProviderResult<vscode.DebugAdapterDescriptor> {
                const config = vscode.workspace.getConfiguration('promptdbg');
                let serverPath = config.get<string>('serverPath');

                if (!serverPath) {
                    // Try to find the bundled server
                    const possiblePaths = [
                        path.join(context.extensionPath, 'bin', 'promptdbg-dap'),
                        path.join(context.extensionPath, '..', '..', 'target', 'release', 'promptdbg'),
                        path.join(context.extensionPath, '..', '..', 'target', 'debug', 'promptdbg'),
                    ];

                    for (const p of possiblePaths) {
                        try {
                            // Synchronous check for debug adapter
                            const fs = require('fs');
                            if (fs.existsSync(p)) {
                                serverPath = p;
                                break;
                            }
                        } catch {
                            // Continue to next path
                        }
                    }
                }

                if (!serverPath) {
                    vscode.window.showErrorMessage(
                        'PromptDbg debug adapter not found. Please build the server.'
                    );
                    return undefined;
                }

                return new vscode.DebugAdapterExecutable(serverPath, ['dap']);
            },
        })
    );
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) {
        return undefined;
    }
    return client.stop();
}
