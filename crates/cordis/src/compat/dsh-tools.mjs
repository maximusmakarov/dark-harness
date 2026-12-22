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
function normalizeToolSchema(schema) {
  if (!schema || typeof schema !== "object" || Array.isArray(schema)) return schema;
  const next = { ...schema };
  const required = Array.isArray(schema.required) ? [...schema.required] : [];
  if (schema.required === true || schema.required === false) delete next.required;
  if (schema.properties && typeof schema.properties === "object" && !Array.isArray(schema.properties)) {
    const properties = {};
    for (const [key, value] of Object.entries(schema.properties)) {
      if (value && typeof value === "object" && value.required === true && !required.includes(key)) {
        required.push(key);
      }
      properties[key] = normalizeToolSchema(value);
    }
    next.properties = properties;
  }
  if (required.length > 0) next.required = required;
  else delete next.required;
  if (schema.items && typeof schema.items === "object") next.items = normalizeToolSchema(schema.items);
  for (const key of ["oneOf", "anyOf", "allOf"]) {
    if (Array.isArray(schema[key])) next[key] = schema[key].map(normalizeToolSchema);
  }
  return next;
}
export function projectToolSchema(parameters) {
  if (!parameters || typeof parameters !== "object") return { type: "object", properties: {} };
  if (parameters.type === "object" && parameters.properties) return normalizeToolSchema(parameters);
  return normalizeToolSchema({ type: "object", properties: parameters });
}
export function defineTool(definition) {
  if (!definition || typeof definition !== "object") {
    throw new TypeError("defineTool expects an object");
  }
  const inputSchema = normalizeToolSchema(definition.inputSchema ?? projectToolSchema(definition.parameters));
  if (inputSchema && typeof inputSchema === "object") {
    inputSchema["x-dshr-agent-context"] = true;
    if (inputSchema.additionalProperties === false) inputSchema.additionalProperties = true;
  }
  return {
    ...definition,
    inputSchema,
  };
}
export default { defineTool, projectToolSchema, normalizeToolSchema, ToolArgsError, ToolContextUnavailableError, TOOL_ABORTED_BEFORE_DISPATCH };
