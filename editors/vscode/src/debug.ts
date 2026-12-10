import * as vscode from 'vscode';
import * as path from 'path';
import { confirmExec } from './skillCommands';
import { cwdFor, toUri } from './util';

type Binary = () => Promise<string | undefined>;

/** Seconds each !`command` may run, as `skillsdbg show --timeout` defaults to. */
const DEFAULT_COMMAND_TIMEOUT_SECS = 120;

function isSkill(file: string | undefined): boolean {
    return !!file && path.basename(file) === 'SKILL.md';
}

class ConfigurationProvider implements vscode.DebugConfigurationProvider {
    resolveDebugConfiguration(
        _folder: vscode.WorkspaceFolder | undefined,
        config: vscode.DebugConfiguration,
    ): vscode.ProviderResult<vscode.DebugConfiguration> {
        // F5 with no launch.json: debug whatever is open.
        if (!config.type && !config.request && !config.name) {
            const doc = vscode.window.activeTextEditor?.document;
            if (doc && (isSkill(doc.fileName) || doc.languageId === 'skill')) {
                return {
                    type: 'skillsdbg',
                    request: 'launch',
                    name: 'Step through skill',
                    skill: '${file}',
                    args: '',
                    exec: false,
                    stopOnEntry: true,
                };
            }
            if (doc && doc.languageId === 'prompt') {
                return {
                    type: 'skillsdbg',
                    request: 'launch',
                    name: 'Debug prompt template',
                    program: '${file}',
                    stopOnEntry: true,
                };
            }
        }
        return config;
    }

    async resolveDebugConfigurationWithSubstitutedVariables(
        folder: vscode.WorkspaceFolder | undefined,
        config: vscode.DebugConfiguration,
    ): Promise<vscode.DebugConfiguration | undefined> {
        let skill: string | undefined = config.skill;
        if (!skill && !config.program) {
            await vscode.window.showInformationMessage(
                'Open a SKILL.md or .prompt.rtpl to debug, or set "skill" / "program" in launch.json.',
            );
            return undefined;
        }
        if (!skill && isSkill(config.program)) {
            skill = config.program;
        }
        if (skill) {
            if (!isSkill(skill) && !path.extname(skill)) {
                skill = path.join(skill, 'SKILL.md'); // a skill directory
            }
            const exec = config.exec === true || config.noCommands === false;
            if (exec && !(await confirmExec(skill))) {
                return undefined;
            }
            config.skill = skill;
            // The raw string, as typed after /name; the adapter splits it the
            // way the agent does. (An array of words is accepted as is.)
            if (typeof config.args !== 'string' && !Array.isArray(config.args)) {
                config.args = typeof config.skillArgs === 'string' ? config.skillArgs : '';
            }
            config.exec = exec;
            config.timeout =
                typeof config.timeout === 'number' && config.timeout > 0 ? config.timeout : DEFAULT_COMMAND_TIMEOUT_SECS;
            // Older adapters read these names.
            config.program = skill;
            config.skillArgs = typeof config.args === 'string' ? config.args : undefined;
            config.noCommands = !exec;
            config.templateOnly = true;
        }
        // Where commands run and ${CLAUDE_PROJECT_DIR}: the workspace folder
        // unless launch.json says otherwise (relative paths are from the folder).
        const base = folder?.uri.fsPath ?? (skill ? cwdFor(skill) : undefined);
        if (typeof config.cwd === 'string' && config.cwd.trim()) {
            config.cwd = base ? path.resolve(base, config.cwd) : config.cwd;
        } else if (base) {
            config.cwd = base;
        }
        config.stopOnEntry = config.stopOnEntry ?? true;
        return config;
    }
}

export function registerDebugger(context: vscode.ExtensionContext, binary: Binary): void {
    context.subscriptions.push(
        vscode.debug.registerDebugConfigurationProvider('skillsdbg', new ConfigurationProvider()),
        vscode.debug.registerDebugAdapterDescriptorFactory('skillsdbg', {
            async createDebugAdapterDescriptor(session) {
                const bin = await binary();
                if (!bin) {
                    return undefined;
                }
                const cwd: string | undefined =
                    session.configuration.cwd || session.workspaceFolder?.uri.fsPath || undefined;
                return new vscode.DebugAdapterExecutable(bin, ['dap'], cwd ? { cwd } : undefined);
            },
        }),
        // Code lens from the language server: "▶ Debug Prompt" with (uri).
        vscode.commands.registerCommand('skillsdbg.debug', async (arg?: unknown) => {
            const uri = toUri(arg) ?? vscode.window.activeTextEditor?.document.uri;
            if (!uri || uri.scheme !== 'file') {
                vscode.window.showErrorMessage('Open a .prompt.rtpl file first.');
                return;
            }
            if (isSkill(uri.fsPath)) {
                await vscode.commands.executeCommand('skillsdbg.debugSkill', uri);
                return;
            }
            await vscode.debug.startDebugging(vscode.workspace.getWorkspaceFolder(uri), {
                type: 'skillsdbg',
                request: 'launch',
                name: `Debug ${path.basename(uri.fsPath)}`,
                program: uri.fsPath,
                stopOnEntry: true,
            });
        }),
    );
}
