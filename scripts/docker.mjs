// The one Node file left (Node is here anyway for Vite): runs a command in the tauri-build Docker
// image, so the host needs neither Rust nor MSVC. `npm run dist` builds the installer
// (docker/build.sh); `npm run version` etc. run `cargo xtask …` there. The repository is mounted
// at /app with named volumes for node_modules, the cargo registry, the MSVC SDK cache and target.
import { spawnSync } from 'node:child_process';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const volumes = [
  `${root}:/app`,
  'achaja-node-modules:/app/node_modules',
  'achaja-target:/target',
  'achaja-cargo:/usr/local/cargo/registry',
  'achaja-xwin:/xwin',
];
const args = ['run', '--rm', ...volumes.flatMap((v) => ['-v', v]), '-w', '/app'];
for (const name of ['TAURI_SIGNING_PRIVATE_KEY', 'TAURI_SIGNING_PRIVATE_KEY_PASSWORD']) {
  if (process.env[name] !== undefined) args.push('-e', name);
}
const command = process.argv.slice(2);
// `cargo xtask …` runs inside src-tauri, where its alias is defined
const cwd = command[0] === 'cargo' ? ['-w', '/app/src-tauri'] : [];
args.push(...cwd, 'tauri-build', ...command);
const result = spawnSync('docker', args, { stdio: 'inherit' });
process.exit(result.status ?? 1);
