export class ToolArgsError extends Error {
  constructor(reasons) {
    const list = Array.isArray(reasons) ? reasons : [String(reasons)];
    super(list.join("; "));
    this.name = "ToolArgsError";
    this.reasons = list;
  }
}
export class ToolContextUnavailableError extends Error {
  constructor(message = "tool context is unavailable") {
    super(message);
    this.name = "ToolContextUnavailableError";
  }
}
export const TOOL_ABORTED_BEFORE_DISPATCH = "TOOL_ABORTED_BEFORE_DISPATCH";
export function projectToolSchema(parameters) {
  if (!parameters || typeof parameters !== "object") return { type: "object", properties: {} };
  if (parameters.type === "object" && parameters.properties) return parameters;
  const properties = {};
  const required = [];
  for (const [key, value] of Object.entries(parameters)) {
    if (!value || typeof value !== "object") continue;
    const next = { ...value };
    if (next.required === true) required.push(key);
    delete next.required;
    properties[key] = next;
  }
  const schema = { type: "object", properties };
  if (required.length > 0) schema.required = required;
  return schema;
}
export function defineTool(definition) {
  if (!definition || typeof definition !== "object") {
    throw new TypeError("defineTool expects an object");
  }
  return {
    ...definition,
    inputSchema: definition.inputSchema ?? projectToolSchema(definition.parameters),
    handler: definition.handler ?? definition.execute,
  };
}
export default { defineTool, projectToolSchema, ToolArgsError, ToolContextUnavailableError, TOOL_ABORTED_BEFORE_DISPATCH };
