"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.activate = activate;
exports.deactivate = deactivate;
const vscode = __importStar(require("vscode"));
const path = __importStar(require("path"));
const node_1 = require("vscode-languageclient/node");
let client;
async function activate(context) {
    console.log('PromptDbg extension activating...');
    // Start the language server
    await startLanguageServer(context);
    // Register commands
    registerCommands(context);
    // Register debug adapter
    registerDebugAdapter(context);
    console.log('PromptDbg extension activated');
}
async function startLanguageServer(context) {
    const config = vscode.workspace.getConfiguration('promptdbg');
    let serverPath = config.get('serverPath');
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
            }
            catch {
                // File doesn't exist, try next
            }
        }
    }
    if (!serverPath) {
        vscode.window.showWarningMessage('PromptDbg LSP server not found. Some features may not work. ' +
            'Please build the server or set promptdbg.serverPath in settings.');
        return;
    }
    const serverOptions = {
        run: {
            command: serverPath,
            args: ['lsp'],
            transport: node_1.TransportKind.stdio,
        },
        debug: {
            command: serverPath,
            args: ['lsp', '--verbose'],
            transport: node_1.TransportKind.stdio,
        },
    };
    const clientOptions = {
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
    client = new node_1.LanguageClient('promptdbg', 'PromptDbg Language Server', serverOptions, clientOptions);
    await client.start();
}
function registerCommands(context) {
    // Debug command
    context.subscriptions.push(vscode.commands.registerCommand('promptdbg.debug', async (uri) => {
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
    }));
    // Run tests command
    context.subscriptions.push(vscode.commands.registerCommand('promptdbg.runTests', async (uri, ruleId) => {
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
    }));
    // Analyze command
    context.subscriptions.push(vscode.commands.registerCommand('promptdbg.analyze', async () => {
        const editor = vscode.window.activeTextEditor;
        if (!editor) {
            vscode.window.showErrorMessage('No active editor');
            return;
        }
        const terminal = vscode.window.createTerminal('PromptDbg Analyze');
        terminal.sendText(`promptdbg analyze "${editor.document.uri.fsPath}"`);
        terminal.show();
    }));
    // Render command
    context.subscriptions.push(vscode.commands.registerCommand('promptdbg.render', async () => {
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
    }));
    // Debug Skill command
    context.subscriptions.push(vscode.commands.registerCommand('promptdbg.debugSkill', async () => {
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
    }));
}
function registerDebugAdapter(context) {
    // Register debug configuration provider
    context.subscriptions.push(vscode.debug.registerDebugConfigurationProvider('promptdbg', {
        resolveDebugConfiguration(_folder, config, _token) {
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
                return vscode.window.showInformationMessage('Cannot find a prompt file to debug').then(_ => undefined);
            }
            return config;
        },
    }));
    // Register debug adapter descriptor factory
    context.subscriptions.push(vscode.debug.registerDebugAdapterDescriptorFactory('promptdbg', {
        createDebugAdapterDescriptor(_session, _executable) {
            const config = vscode.workspace.getConfiguration('promptdbg');
            let serverPath = config.get('serverPath');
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
                    }
                    catch {
                        // Continue to next path
                    }
                }
            }
            if (!serverPath) {
                vscode.window.showErrorMessage('PromptDbg debug adapter not found. Please build the server.');
                return undefined;
            }
            return new vscode.DebugAdapterExecutable(serverPath, ['dap']);
        },
    }));
}
function deactivate() {
    if (!client) {
        return undefined;
    }
    return client.stop();
}
//# sourceMappingURL=extension.js.map