import { describe, expect, it } from "vitest";
import { Invoice } from "../src/srp/Invoice.js";
import { hasParamTypes, loadDeclarations, methodsOf } from "./helpers/source.js";

describe("SRP refactoring tests", () => {
  it("Invoice.summary should keep the same behavior", () => {
    const invoice = new Invoice("Alice", 42.5);

    expect(invoice.summary()).toBe("Alice owes 42.5");
  });

  it("Invoice should no longer contain non-SRP methods (saveToFile, sendEmail)", () => {
    const names = Object.getOwnPropertyNames(Invoice.prototype);

    expect(names).not.toContain("saveToFile");
    expect(names).not.toContain("sendEmail");
    expect(names).not.toContain("save");
    expect(names).not.toContain("send");
  });

  it("Responsibilities are extracted into dedicated classes with proper methods and signatures", () => {
    const expectedMethods: Record<string, string[]> = {
      saveToFile: ["Invoice", "string"],
      send: ["Invoice", "string"],
    };

    const otherClasses = loadDeclarations("srp").filter((d) => d.name !== "Invoice");

    for (const [keyword, expectedParams] of Object.entries(expectedMethods)) {
      const found = otherClasses
        .flatMap(methodsOf)
        .some((method) => hasParamTypes(method, expectedParams));

      expect(found, `expected a method like ${keyword}(invoice: Invoice, x: string) outside Invoice`).toBe(true);
    }
  });
});
