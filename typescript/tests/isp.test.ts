import { describe, expect, it } from "vitest";
import { OldPrinter } from "../src/isp/OldPrinter.js";
import { findDeclaration, hasMethod, listFileNames, loadDeclarations, methodsOf } from "./helpers/source.js";

describe("ISP refactoring tests", () => {
  it("Printer.print should keep the same behavior", () => {
    const printer = new OldPrinter();
    expect(printer.print("doc")).toBe("printing: doc");
  });

  it("Fat interface should no longer exist after refactor (no MultiFunctionDevice)", () => {
    expect(listFileNames("isp")).not.toContain("MultiFunctionDevice");
    expect(findDeclaration(loadDeclarations("isp"), "MultiFunctionDevice")).toBeUndefined();
  });

  it("Non-capable devices should not declare unrelated methods (no throwing hacks)", () => {
    const declared = methodsOf(findDeclaration(loadDeclarations("isp"), "OldPrinter")).map((m) => m.name);

    expect(declared).not.toContain("scan");
    expect(declared).not.toContain("fax");
  });

  it("Capabilities are exposed via segregated contracts (Printable, Scannable, Faxable)", () => {
    const contracts = loadDeclarations("isp").filter((d) => d.kind === "interface" || d.kind === "type");

    const printInterface = contracts.find((c) => hasMethod(c, "print", ["string"], "string"));
    const scanInterface = contracts.find((c) => hasMethod(c, "scan", ["string"], "string"));

    expect(printInterface, "expected an interface with print(content: string): string").toBeDefined();
    expect(scanInterface, "expected an interface with scan(content: string): string").toBeDefined();
  });
});
