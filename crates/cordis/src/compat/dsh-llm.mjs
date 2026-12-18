import { randomUUID } from "node:crypto";
function build(role, input = {}) {
  const message = {
    id: input.id ?? randomUUID(),
    role,
    content: Array.isArray(input.content) ? input.content : [],
  };
  if (input.source !== undefined) message.source = input.source;
  for (const [key, value] of Object.entries(input)) {
    if (!["id", "content", "source"].includes(key)) message[key] = value;
  }
  return message;
}
export function createUserMessage(input) { return build("user", input); }
export function createAssistantMessage(input) { return build("assistant", input); }
export function createSystemMessage(input) { return build("system", input); }
export function createDeveloperMessage(input) { return build("developer", input); }
export function createToolResultMessage(input = {}) {
  return {
    id: input.id ?? randomUUID(),
    role: "tool",
    source: { callId: input.callId },
    content: Array.isArray(input.content) ? input.content : [],
    isError: input.isError === true,
  };
}
export function createMessage(role, input) {
  return typeof role === "string" ? build(role, input) : build(input?.role ?? "user", role);
}
export class LlmError extends Error {
  constructor(message, failure, options) {
    super(message, options);
    this.name = "LlmError";
    this.failure = failure;
  }
}
export function ReasoningEffortId(value) { return value; }
export default { createUserMessage, createAssistantMessage, createSystemMessage, createDeveloperMessage, createToolResultMessage, createMessage, LlmError, ReasoningEffortId };
