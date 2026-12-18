export const BUNDLED_SKILL_RANK = 600;
const SKILL_NAME = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
export function isSkillName(name) { return typeof name === "string" && SKILL_NAME.test(name); }
export function isModelInvocable(skill) { return Boolean(skill && skill.invocation && skill.invocation.modelInvocable); }
export function isUserInvocable(skill) { return Boolean(skill && skill.invocation && skill.invocation.userInvocable); }
export function escapeText(value) {
  return String(value).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}
export function renderSkillContent(skill) {
  return `<skill_content name="${skill.name}">\n<skill_resources>\n</skill_resources>\n\n<skill_instructions>\n${skill.content}\n</skill_instructions>\n</skill_content>`;
}
export default { BUNDLED_SKILL_RANK, isSkillName, isModelInvocable, isUserInvocable, escapeText, renderSkillContent };
