/**
 * TypeScript types are erased at runtime, so (unlike Java reflection) we can't
 * inspect interfaces or parameter types of a running program. Instead, these
 * helpers parse the exercise sources with the TypeScript compiler API and expose
 * a small "reflection-like" model of the declared classes, interfaces and types.
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import ts from "typescript";

export type Param = { name: string; type: string };

export type Member = {
  name: string;
  kind: "method" | "property" | "constructor";
  params: Param[];
  /** Return type for methods, declared type for properties. */
  type: string;
};

export type Declaration = {
  name: string;
  kind: "class" | "interface" | "type";
  isAbstract: boolean;
  members: Member[];
  file: string;
};

const SRC_ROOT = resolve(import.meta.dirname, "../../src");

/** Lists every class / interface / object type alias declared under `src/<principle>`. */
export function loadDeclarations(principle: string): Declaration[] {
  return listTsFiles(join(SRC_ROOT, principle)).flatMap(parseFile);
}

/** Lists the base names (without extension) of the files under `src/<principle>`. */
export function listFileNames(principle: string): string[] {
  return listTsFiles(join(SRC_ROOT, principle)).map((f) =>
    f.split(/[\\/]/).pop()!.replace(/\.ts$/, ""),
  );
}

export function findDeclaration(decls: Declaration[], name: string): Declaration | undefined {
  return decls.find((d) => d.name === name);
}

export function methodsOf(decl: Declaration | undefined): Member[] {
  return decl?.members.filter((m) => m.kind === "method") ?? [];
}

/** True when the member's parameter types are exactly `types` (in order). */
export function hasParamTypes(member: Member, types: string[]): boolean {
  return (
    member.params.length === types.length &&
    member.params.every((p, i) => p.type === normalize(types[i]))
  );
}

/** True when `decl` declares a method `name(<paramTypes>): <returnType>`. */
export function hasMethod(
  decl: Declaration,
  name: string,
  paramTypes: string[],
  returnType: string,
): boolean {
  return methodsOf(decl).some(
    (m) => m.name === name && hasParamTypes(m, paramTypes) && m.type === normalize(returnType),
  );
}

// ---------------------------------------------------------------------------

function listTsFiles(dir: string): string[] {
  let entries: string[];
  try {
    entries = readdirSync(dir);
  } catch {
    return [];
  }
  return entries.flatMap((entry) => {
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) return listTsFiles(full);
    return full.endsWith(".ts") && !full.endsWith(".d.ts") ? [full] : [];
  });
}

function normalize(type: string): string {
  return type.replace(/\s+/g, "");
}

function typeText(node: ts.TypeNode | undefined, sf: ts.SourceFile, fallback = "any"): string {
  return node ? normalize(node.getText(sf)) : fallback;
}

function paramsOf(
  params: ts.NodeArray<ts.ParameterDeclaration>,
  sf: ts.SourceFile,
): Param[] {
  return params.map((p) => ({ name: p.name.getText(sf), type: typeText(p.type, sf) }));
}

function memberName(name: ts.PropertyName | undefined, sf: ts.SourceFile): string {
  if (!name) return "";
  if (ts.isIdentifier(name) || ts.isPrivateIdentifier(name)) return name.text;
  if (ts.isStringLiteral(name) || ts.isNumericLiteral(name)) return name.text;
  return name.getText(sf);
}

function hasModifier(node: ts.Node, kind: ts.SyntaxKind): boolean {
  return ts.canHaveModifiers(node) && (ts.getModifiers(node) ?? []).some((m) => m.kind === kind);
}

function functionLikeMember(
  name: string,
  fn: ts.SignatureDeclarationBase,
  sf: ts.SourceFile,
): Member {
  return { name, kind: "method", params: paramsOf(fn.parameters, sf), type: typeText(fn.type, sf) };
}

function membersOf(
  elements: ts.NodeArray<ts.ClassElement | ts.TypeElement>,
  sf: ts.SourceFile,
): Member[] {
  const members: Member[] = [];
  for (const el of elements) {
    if (ts.isMethodDeclaration(el) || ts.isMethodSignature(el)) {
      members.push(functionLikeMember(memberName(el.name, sf), el, sf));
    } else if (ts.isConstructorDeclaration(el)) {
      members.push({ name: "constructor", kind: "constructor", params: paramsOf(el.parameters, sf), type: "" });
      // Parameter properties (`constructor(private readonly x: X)`) are fields too.
      for (const p of el.parameters) {
        if (ts.getModifiers(p)?.length) {
          members.push({ name: p.name.getText(sf), kind: "property", params: [], type: typeText(p.type, sf) });
        }
      }
    } else if (ts.isPropertyDeclaration(el) || ts.isPropertySignature(el)) {
      const name = memberName(el.name, sf);
      const init = ts.isPropertyDeclaration(el) ? el.initializer : undefined;
      if (el.type && ts.isFunctionTypeNode(el.type)) {
        members.push(functionLikeMember(name, el.type, sf));
      } else if (init && (ts.isArrowFunction(init) || ts.isFunctionExpression(init))) {
        members.push(functionLikeMember(name, init, sf));
      } else {
        members.push({ name, kind: "property", params: [], type: typeText(el.type, sf) });
      }
    }
  }
  return members;
}

function parseFile(file: string): Declaration[] {
  const sf = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const decls: Declaration[] = [];
  for (const stmt of sf.statements) {
    if (ts.isClassDeclaration(stmt) && stmt.name) {
      decls.push({
        name: stmt.name.text,
        kind: "class",
        isAbstract: hasModifier(stmt, ts.SyntaxKind.AbstractKeyword),
        members: membersOf(stmt.members, sf),
        file,
      });
    } else if (ts.isInterfaceDeclaration(stmt)) {
      decls.push({ name: stmt.name.text, kind: "interface", isAbstract: true, members: membersOf(stmt.members, sf), file });
    } else if (ts.isTypeAliasDeclaration(stmt) && ts.isTypeLiteralNode(stmt.type)) {
      decls.push({ name: stmt.name.text, kind: "type", isAbstract: true, members: membersOf(stmt.type.members, sf), file });
    }
  }
  return decls;
}
