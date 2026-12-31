// Crea el instalador de CLRS SDK para el sistema en el que se ejecuta, y su suma SHA-256.
//
// Uso:
//   node scripts/package-sdk.mjs [--output dist]
//
// En Windows da `clrs-sdk-<versión>-windows-x64.exe`; en Linux, `clrs-sdk-<versión>-linux-x64.tar.gz`. Usa `cargo`, o el que diga la
// variable CARGO. Los que se publican los crea GitHub: ver `.github/workflows/sdk.yml`.
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { describeSum, sumOf } from "./Checksums.mjs";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const IS_WINDOWS = process.platform === "win32";
const SUFFIX = IS_WINDOWS ? ".exe" : "";
const CARGO = process.env.CARGO ?? "cargo";
const PROGRAMS = ["clrs", "clrs-console", "clrs-gui"];
const REMOVING = IS_WINDOWS
    ? "Para quitarlo: Configuración, Aplicaciones, Aplicaciones instaladas, CLRS SDK."
    : "Para quitarlo:\n\n  sh ~/.local/share/clrs-sdk/desinstalar.sh";

const { values: options } = parseArgs({
    options: { output: { type: "string", default: path.join(ROOT, "dist") } }
});

if (!IS_WINDOWS && process.platform !== "linux") {
    console.error("CLRS SDK es para Windows y Linux.");
    process.exit(2);
}

const version = /^version = "(.+)"$/mu.exec(readFileSync(path.join(ROOT, "Cargo.toml"), "utf8"))[1];
const name = `clrs-sdk-${version}-${IS_WINDOWS ? "windows" : "linux"}-x64`;
const output = path.resolve(options.output);
const temporary = mkdtempSync(path.join(os.tmpdir(), "clrs-sdk-package-"));

try {
    const target = build(["--package", "clrs"]);
    const folder = path.join(temporary, name);

    collect(folder, target);
    mkdirSync(output, { recursive: true });

    const file = IS_WINDOWS ? packWindows(folder) : packLinux(folder);
    const { size } = statSync(file);

    writeFileSync(`${file}.sha256`, describeSum(sumOf(file), path.basename(file)));
    console.log(`${file}\n${(size / 2 ** 20).toFixed(1)} MB, SHA-256 ${sumOf(file)}`);
} finally {
    rmSync(temporary, { recursive: true, force: true });
}

/** Compila como se publica. Da la carpeta donde queda. */
function build(args, environment = {}) {
    execFileSync(CARGO, ["build", "--release", "--locked", ...args], {
        cwd: ROOT, stdio: "inherit", env: { ...process.env, ...environment }
    });

    return path.join(process.env.CARGO_TARGET_DIR ?? path.join(ROOT, "target"), "release");
}

/** Lo que se instala. Lo que abre o ejecuta una persona se entrega con su nombre en español. */
function collect(folder, target) {
    mkdirSync(path.join(folder, "bin"), { recursive: true });
    for (const program of PROGRAMS) {
        const own = path.join(folder, "bin", program + SUFFIX);

        copyFileSync(path.join(target, program + SUFFIX), own);
        chmodSync(own, 0o755);
    }

    const notices = execFileSync(path.join(target, `clrs${SUFFIX}`), ["--licencias"], { encoding: "utf8", maxBuffer: 2 ** 26 });
    const license = readFileSync(path.join(ROOT, "LICENSE"), "utf8");
    const readme = readFileSync(path.join(ROOT, "installer/readme.txt"), "utf8").replace("{{version}}", version).replace("{{removing}}", REMOVING);

    writeText(path.join(folder, "LICENCIAS.txt"), `CLRS SDK ${version}\n\n${license.trim()}\n\n\n${notices.trim()}\n`);
    writeText(path.join(folder, "LEEME.txt"), readme);
}

/** Un texto que se abre bien en el editor de cada sistema. */
function writeText(file, text) {
    const lines = text.replace(/\r\n/gu, "\n");

    writeFileSync(file, IS_WINDOWS ? lines.replace(/\n/gu, "\r\n") : lines);
}

function packWindows(folder) {
    const packed = path.join(temporary, "package");
    const target = build(["--package", "installer", "--bin", "uninstall", "--bin", "pack"]);

    copyFileSync(path.join(target, "uninstall.exe"), path.join(folder, "desinstalar.exe"));
    execFileSync(path.join(target, "pack.exe"), [folder, packed], { stdio: "inherit" });
    build(["--package", "installer", "--bin", "install"], { CLRS_SDK_PACKAGE: packed });

    const file = path.join(output, `${name}.exe`);

    copyFileSync(path.join(target, "install.exe"), file);

    return file;
}

function packLinux(folder) {
    for (const [script, delivered] of [["install.sh", "instalar.sh"], ["uninstall.sh", "desinstalar.sh"]]) {
        copyFileSync(path.join(ROOT, "installer/linux", script), path.join(folder, delivered));
        chmodSync(path.join(folder, delivered), 0o755);
    }

    const file = path.join(output, `${name}.tar.gz`);

    if (existsSync(file)) { rmSync(file); }
    // De nadie en particular: el nombre de quien lo creó no le dice nada a quien lo instala.
    execFileSync("tar", ["--create", "--gzip", "--file", file, "--owner=0", "--group=0", "--numeric-owner", "--sort=name", "--directory", temporary, name],
        { env: { ...process.env, GZIP: "-9" } });

    return file;
}
