#!/usr/bin/env node
import { spawnSync } from "child_process";
import { chmodSync, existsSync } from "fs";
import { join, dirname } from "path";

const PLATFORMS: Record<string, string> = { darwin: "darwin", linux: "linux", win32: "win32" };
const ARCHS: Record<string, string> = { x64: "x64", arm64: "arm64" };

function resolvePackage(packageName: string): string | null {
  try {
    return require.resolve(`${packageName}/package.json`);
  } catch {
    return null;
  }
}

function getBinaryPath(): string {
  // Explicit override: a local build, a binary from the releases page, etc.
  const override = process.env.SKILLSDBG_BINARY;
  if (override) {
    if (existsSync(override)) return override;
    console.error(`SKILLSDBG_BINARY is set but ${override} does not exist.`);
    process.exit(1);
  }

  const platform = PLATFORMS[process.platform];
  const arch = ARCHS[process.arch];

  if (!platform || !arch) {
    console.error(`Unsupported platform: ${process.platform}-${process.arch}`);
    console.error("Supported: linux-x64, linux-arm64, darwin-x64, darwin-arm64, win32-x64");
    console.error("Or build it yourself:  cargo install skillsdbg");
    process.exit(1);
  }

  const packageName = `@agentskillspro/skillsdbg-${platform}-${arch}`;
  const binaryName = process.platform === "win32" ? "skillsdbg.exe" : "skillsdbg";

  const packagePath = resolvePackage(packageName);
  if (packagePath) {
    const binPath = join(dirname(packagePath), "bin", binaryName);
    if (existsSync(binPath)) return binPath;
  }

  const alternativePaths = [
    join(__dirname, "..", "node_modules", packageName, "bin", binaryName),
    join(__dirname, "..", "..", "..", packageName, "bin", binaryName),
  ];
  for (const altPath of alternativePaths) {
    if (existsSync(altPath)) return altPath;
  }

  console.error(`skillsdbg binary not found for ${platform}-${arch}.`);
  console.error(
    "Try reinstalling:  npm uninstall @agentskillspro/skillsdbg && npm install @agentskillspro/skillsdbg",
  );
  console.error("Or install via cargo:  cargo install skillsdbg");
  console.error("Or point SKILLSDBG_BINARY at a skillsdbg binary you already have.");
  process.exit(1);
}

function run(binaryPath: string, args: string[]) {
  return spawnSync(binaryPath, args, { stdio: "inherit", shell: false });
}

function main(): void {
  const binaryPath = getBinaryPath();
  const args = process.argv.slice(2);
  let result = run(binaryPath, args);

  // Some package managers drop the executable bit; restore it once and retry.
  if ((result.error as NodeJS.ErrnoException | undefined)?.code === "EACCES") {
    try {
      chmodSync(binaryPath, 0o755);
      result = run(binaryPath, args);
    } catch {
      // fall through to the error below
    }
  }

  if (result.error) {
    const code = (result.error as NodeJS.ErrnoException).code;
    if (code === "ENOENT") console.error(`Failed to execute skillsdbg: binary not found at ${binaryPath}`);
    else if (code === "EACCES") console.error(`Failed to execute skillsdbg: permission denied for ${binaryPath}`);
    else console.error(`Failed to execute skillsdbg: ${result.error.message}`);
    process.exit(1);
  }
  if (result.signal) {
    process.kill(process.pid, result.signal);
  }
  process.exit(result.status ?? 1);
}

main();
