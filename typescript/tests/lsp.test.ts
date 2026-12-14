import { describe, expect, it } from "vitest";
import { Sparrow } from "../src/lsp/Sparrow.js";
import { findDeclaration, hasMethod, loadDeclarations, methodsOf } from "./helpers/source.js";

const declaresFly = (name: string) =>
  methodsOf(findDeclaration(loadDeclarations("lsp"), name)).some(
    (m) => m.name === "fly" && m.params.length === 0,
  );

describe("LSP refactoring tests", () => {
  it("Sparrow.fly should keep the same behavior", () => {
    const sparrow = new Sparrow();
    expect(sparrow.fly()).toBe("flap");
  });

  it("Bird should no longer expose non-LSP method fly()", () => {
    expect(declaresFly("Bird")).toBe(false);
  });

  it("Non-flying birds should not define a fly() method (no throwing hacks)", () => {
    expect(declaresFly("Ostrich")).toBe(false);
  });

  it("Flying capability is extracted behind a Flyable contract with a fly() method", () => {
    const flyable = loadDeclarations("lsp").find(
      (d) => (d.kind === "interface" || d.kind === "type") && d.name === "Flyable",
    );
    expect(flyable, "expected an interface Flyable in src/lsp").toBeDefined();

    expect(hasMethod(flyable!, "fly", [], "string")).toBe(true);
  });
});
