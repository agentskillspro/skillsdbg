import * as vscode from 'vscode';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';

export const DOCS_URL = 'https://skillsdbg.agentskillspro.com';

const INSTALL = {
    npm: 'npm install -g @agentskillspro/skillsdbg',
    npx: 'npx @agentskillspro/skillsdbg',
    cargo: 'cargo install skillsdbg',
    curl: 'curl -fsSL https://github.com/agentskillspro/skillsdbg/releases/latest/download/install.sh | sh',
};

const EXE = process.platform === 'win32' ? 'skillsdbg.exe' : 'skillsdbg';
const WIN_PLATFORM_PKG = path.join('@agentskillspro', 'skillsdbg-win32-x64', 'bin', 'skillsdbg.exe');

function isExecutable(file: string): boolean {
    try {
        const st = fs.statSync(file);
        if (!st.isFile()) {
            return false;
        }
        if (process.platform !== 'win32') {
            fs.accessSync(file, fs.constants.X_OK);
        }
        return true;
    } catch {
        return false;
    }
}

function expand(p: string): string {
    const folder = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? '';
    return p
        .replace(/^~(?=$|[\\/])/, os.homedir())
        .replace(/\$\{userHome\}/g, os.homedir())
        .replace(/\$\{workspaceFolder\}/g, folder);
}

/**
 * On Windows, `npm install -g` puts a `skillsdbg.cmd` shim on PATH. Node won't
 * spawn .cmd files without a shell, so look for the real .exe the shim wraps.
 */
function windowsNpmShimTarget(dir: string): string | undefined {
    if (process.platform !== 'win32' || !fs.existsSync(path.join(dir, 'skillsdbg.cmd'))) {
        return undefined;
    }
    const candidates = [
        path.join(dir, 'node_modules', WIN_PLATFORM_PKG),
        path.join(dir, 'node_modules', '@agentskillspro', 'skillsdbg', 'node_modules', WIN_PLATFORM_PKG),
    ];
    return candidates.find(isExecutable);
}

export interface Resolution {
    path?: string;
    /** Set when skillsdbg.path points somewhere that doesn't exist. */
    badSetting?: string;
}

export function resolveBinary(context: vscode.ExtensionContext): Resolution {
    const config = vscode.workspace.getConfiguration('skillsdbg');
    const configured = (config.get<string>('path') || config.get<string>('serverPath') || '').trim();
    if (configured) {
        const p = expand(configured);
        return isExecutable(p) ? { path: p } : { badSetting: p };
    }

    for (const dir of (process.env.PATH ?? '').split(path.delimiter)) {
        if (!dir) {
            continue;
        }
        const candidate = path.join(dir, EXE);
        if (isExecutable(candidate)) {
            return { path: candidate };
        }
        const shimTarget = windowsNpmShimTarget(dir);
        if (shimTarget) {
            return { path: shimTarget };
        }
    }

    // VS Code started from a desktop launcher often has a shorter PATH than your shell.
    const home = os.homedir();
    const extra = [
        path.join(home, '.local', 'bin'),
        path.join(home, '.cargo', 'bin'),
        '/opt/homebrew/bin',
        '/usr/local/bin',
    ];
    for (const dir of extra) {
        const candidate = path.join(dir, EXE);
        if (isExecutable(candidate)) {
            return { path: candidate };
        }
    }

    // Running the extension from this repository (F5): use the workspace build.
    if (context.extensionMode === vscode.ExtensionMode.Development) {
        for (const profile of ['debug', 'release']) {
            const candidate = path.join(context.extensionPath, '..', '..', 'target', profile, EXE);
            if (isExecutable(candidate)) {
                return { path: candidate };
            }
        }
    }
    return {};
}

let helpShowing = false;

/**
 * Explain how to install skillsdbg. Resolves to true if the user says they
 * installed it (the caller should retry resolution).
 */
export async function showInstallHelp(resolution: Resolution = {}): Promise<boolean> {
    if (helpShowing) {
        return false;
    }
    helpShowing = true;
    try {
        if (resolution.badSetting) {
            const open = 'Open settings';
            const choice = await vscode.window.showErrorMessage(
                `skillsdbg.path points to ${resolution.badSetting}, which isn't an executable file.`,
                open,
            );
            if (choice === open) {
                await vscode.commands.executeCommand('workbench.action.openSettings', 'skillsdbg.path');
            }
            return false;
        }

        const copyNpm = 'Copy npm command';
        const copyCurl = 'Copy install.sh command';
        const copyCargo = 'Copy cargo command';
        const docs = 'Docs';
        const buttons = process.platform === 'win32'
            ? [copyNpm, copyCargo, docs]
            : [copyNpm, copyCurl, copyCargo, docs];
        const choice = await vscode.window.showWarningMessage(
            'skillsdbg needs its command-line tool to show what your skills send. ' +
                `Install it once (try it first with: ${INSTALL.npx}), then click "I've installed it".`,
            ...buttons,
        );

        const commands: Record<string, string> = {
            [copyNpm]: INSTALL.npm,
            [copyCurl]: INSTALL.curl,
            [copyCargo]: INSTALL.cargo,
        };
        if (choice === docs) {
            await vscode.env.openExternal(vscode.Uri.parse(DOCS_URL));
            return false;
        }
        if (!choice) {
            return false;
        }
        await vscode.env.clipboard.writeText(commands[choice]);
        const done = "I've installed it";
        const setPath = 'Set path…';
        const next = await vscode.window.showInformationMessage(
            `Copied: ${commands[choice]}. Run it in a terminal.`,
            done,
            setPath,
        );
        if (next === setPath) {
            await vscode.commands.executeCommand('workbench.action.openSettings', 'skillsdbg.path');
            return false;
        }
        return next === done;
    } finally {
        helpShowing = false;
    }
}

/** Resolve the binary, walking the user through installing it if needed. */
export async function requireBinary(context: vscode.ExtensionContext): Promise<string | undefined> {
    let resolution = resolveBinary(context);
    while (!resolution.path) {
        const retry = await showInstallHelp(resolution);
        if (!retry) {
            return undefined;
        }
        resolution = resolveBinary(context);
        if (!resolution.path) {
            vscode.window.showWarningMessage(
                "Still can't find skillsdbg. If you installed it somewhere unusual, set skillsdbg.path.",
            );
            return undefined;
        }
    }
    return resolution.path;
}
