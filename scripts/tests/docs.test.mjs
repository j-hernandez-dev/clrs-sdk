import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../../", import.meta.url));
const documents = [
    "README.md", "NOTICES.md",
    ...readdirSync(path.join(ROOT, "docs"), { recursive: true }).filter(name => name.endsWith(".md")).map(name => `docs/${name.replaceAll("\\", "/")}`)
];

/** El texto sin sus ejemplos de código, que pueden llevar almohadillas y corchetes. */
const read = file => readFileSync(file, "utf8").replace(/^```[^]*?^```/gmu, "");

/** El nombre con el que GitHub enlaza un título. */
const anchorOf = title => title.toLowerCase().replace(/\]\([^)]*\)/gu, "").replace(/[^\p{L}\p{N}\s_-]/gu, "").trim().replace(/\s/gu, "-");

const anchorsIn = file => new Set([...read(file).matchAll(/^#+ (.+)$/gmu)].map(([, title]) => anchorOf(title)));

test("los enlaces de los documentos llevan a algo que existe", () => {
    const broken = documents.flatMap(name => {
        const file = path.join(ROOT, name);

        return [...read(file).matchAll(/\]\(([^)\s]+)\)|\bsrc(?:set)?="([^"]+)"/gu)].map(([, link, image]) => link ?? image).filter(link => {
            if (/^https?:/u.test(link)) { return false; }

            const [target, anchor] = decodeURIComponent(link).split("#");
            const destination = target === "" ? file : path.resolve(path.dirname(file), target);

            return !existsSync(destination) || anchor != null && !anchorsIn(destination).has(anchor);
        }).map(link => `${name}: ${link}`);
    });

    assert.deepEqual(broken, []);
});

test("el índice lleva a todos los documentos", () => {
    const index = read(path.join(ROOT, "docs/README.md"));
    const missing = documents.filter(name => name.startsWith("docs/") && name !== "docs/README.md" && !index.includes(`](${name.slice("docs/".length)})`));

    assert.deepEqual(missing, []);
});
