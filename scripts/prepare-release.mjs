// Prepara lo que acompaña a los paquetes de una versión de CLRS SDK: sus sumas, el texto de la publicación y, si se pide, la página de descarga.
//
// Uso:
//   node scripts/prepare-release.mjs <carpeta con los paquetes> [--output dist/release] [--tag v4.0.0-beta.1] [--page template.html]
//
// En la carpeta tienen que estar los dos paquetes que crea `package-sdk.mjs`, con sus `.sha256`. Ahí deja `SHA256SUMS`, y en la de salida,
// `notes.md`. Con `--page` rellena además esa plantilla, que no está en el repositorio. Con `--tag` comprueba además que la etiqueta sea la de esta versión.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { describeSum } from "./Checksums.mjs";
import { describeRelease, fill, largestPicture, PACKAGES, tagOf } from "./DownloadPage.mjs";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const { values: options, positionals: [folder] } = parseArgs({
    allowPositionals: true,
    options: {
        output: { type: "string", default: path.join(ROOT, "dist/release") }, tag: { type: "string" }, page: { type: "string" }
    }
});

if (folder == null) {
    console.error("Falta la carpeta con los paquetes.");
    process.exit(2);
}

const version = /^version = "(.+)"$/mu.exec(readFileSync(path.join(ROOT, "Cargo.toml"), "utf8"))[1];

if (options.tag != null && options.tag !== tagOf(version)) {
    console.error(`La etiqueta es ${options.tag}, y la de esta versión es ${tagOf(version)}.`);
    process.exit(1);
}

const data = describeRelease(version, folder, new Date());

mkdirSync(options.output, { recursive: true });
if (options.page != null) {
    writeFileSync(path.join(options.output, "index.html"), fill(readFileSync(options.page, "utf8"), data));
    writeFileSync(path.join(options.output, "clrs.png"), largestPicture(readFileSync(path.join(ROOT, "clrs/icon/clrs.ico"))));
}
writeFileSync(path.join(options.output, "notes.md"), fill(readFileSync(path.join(ROOT, "release/notes.md"), "utf8"), data));
writeFileSync(path.join(folder, "SHA256SUMS"), Object.keys(PACKAGES).map(system => describeSum(data[`${system}.sum`], data[`${system}.name`])).join(""));
console.log(`CLRS SDK ${version}: ${options.output}`);
