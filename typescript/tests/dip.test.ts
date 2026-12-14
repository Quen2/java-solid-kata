import { describe, expect, it } from "vitest";
import { EmailSender } from "../src/dip/EmailSender.js";
import { findDeclaration, hasMethod, hasParamTypes, loadDeclarations, methodsOf } from "./helpers/source.js";

describe("DIP refactoring tests", () => {
  it("EmailSender.send should keep the same behavior", () => {
    const emailSender = new EmailSender();
    expect(emailSender.send("hello")).toBe("email: hello");
  });

  it("A MessageSender contract exists with send(string) method", () => {
    const messageSender = loadDeclarations("dip").find(
      (d) => (d.kind === "interface" || d.kind === "type") && d.name === "MessageSender",
    );
    expect(messageSender, "expected an interface MessageSender in src/dip").toBeDefined();

    expect(hasMethod(messageSender!, "send", ["string"], "string")).toBe(true);
  });

  it("NotificationService depends on abstraction via constructor injection", () => {
    const service = findDeclaration(loadDeclarations("dip"), "NotificationService");
    expect(service).toBeDefined();
    const constructors = service!.members.filter((m) => m.kind === "constructor");

    const hasCtorWithInterface = constructors.some((c) => hasParamTypes(c, ["MessageSender"]));
    expect(hasCtorWithInterface).toBe(true);

    // No explicit constructor means an implicit no-arg one.
    const hasNoArgCtor = constructors.length === 0 || constructors.some((c) => c.params.length === 0);
    expect(hasNoArgCtor).toBe(false);

    const hasConcreteField = service!.members.some(
      (m) => m.kind === "property" && (m.type === "EmailSender" || m.type === "SmsSender"),
    );
    expect(hasConcreteField).toBe(false);
  });

  it("High-level notify method delegates to injected abstraction (single string parameter)", () => {
    const methods = methodsOf(findDeclaration(loadDeclarations("dip"), "NotificationService"));

    const hasSimpleNotify = methods.some((m) => m.type === "string" && hasParamTypes(m, ["string"]));
    expect(hasSimpleNotify).toBe(true);

    const hasChannelBasedApi = methods.some(
      (m) => m.name.toLowerCase().includes("notify") && hasParamTypes(m, ["string", "string"]),
    );
    expect(hasChannelBasedApi).toBe(false);
  });
});
