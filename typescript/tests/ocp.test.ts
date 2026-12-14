import { describe, expect, it } from "vitest";
import { findDeclaration, hasParamTypes, loadDeclarations, methodsOf } from "./helpers/source.js";

describe("OCP refactoring tests", () => {
  it("Calculator should no longer expose non-OCP method computeDiscount(string, number)", () => {
    const calculator = findDeclaration(loadDeclarations("ocp"), "DiscountCalculator");

    const hasBadMethod = methodsOf(calculator).some((m) => hasParamTypes(m, ["number"]));

    expect(hasBadMethod).toBe(false);
  });

  it("Responsibilities are extracted into dedicated classes with an apply(number) method", () => {
    const otherClasses = loadDeclarations("ocp").filter((d) => d.name !== "DiscountCalculator");

    const foundApplyMethod = otherClasses
      .flatMap(methodsOf)
      .some((method) => hasParamTypes(method, ["number"]));

    expect(foundApplyMethod).toBe(true);
  });

  it("Calculator should not rely on string-based conditions in computeDiscount", () => {
    const calculator = findDeclaration(loadDeclarations("ocp"), "DiscountCalculator");

    const hasStringBasedMethod = methodsOf(calculator).some(
      (m) => m.name === "computeDiscount" && m.params.some((p) => /\bstring\b/.test(p.type)),
    );

    expect(hasStringBasedMethod).toBe(false);
  });

  it("Discount strategies share a common contract (interface or abstract class)", () => {
    const hasCommonContract = loadDeclarations("ocp").some(
      (d) => d.kind === "interface" || d.kind === "type" || d.isAbstract,
    );

    expect(hasCommonContract).toBe(true);
  });
});
