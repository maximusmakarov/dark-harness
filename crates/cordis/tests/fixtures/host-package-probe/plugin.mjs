// Host-package compatibility probe: the Node half imports a real DSH host
// package and registers a tool through `defineTool`, the way DSH plugins do.
import { defineTool, ToolArgsError } from '@deepseek-ai/dsh-tools'
import { createAssistantMessage } from '@deepseek-ai/dsh-llm'

export default {
  apply(ctx) {
    ctx.tools.register(defineTool({
      name: 'host_package_echo',
      description: 'Echoes text through the @deepseek-ai/dsh-tools shim',
      parameters: {
        text: { type: 'string', required: true, description: 'Text to echo' },
      },
      async execute(args) {
        if (typeof args.text !== 'string' || args.text.length === 0) {
          throw new ToolArgsError(['text is required'])
        }
        let llm = '';
        for await (const chunk of ctx.llm.stream({
          messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }],
        })) {
          if (chunk.type === 'text-delta') llm += chunk.text;
        }
        const persisted = await ctx.sessionPersistence.list();
        const stat = await ctx.sessionPersistence.stat('ses_demo');
        return {
          text: args.text,
          role: createAssistantMessage({ content: [], source: { provider: 'test', model: 'test' } }).role,
          sessions: persisted.length,
          stat: stat !== undefined,
          query: ctx.sessionQuery.list().length,
          presets: ctx.agentPresets.list().length,
          defaultModel: ctx.agentDefaultModel.get().model,
          workspaces: ctx.workspaceRegistry.list().length,
          packages: ctx.pluginPackages.list().length,
          jobs: ctx.jobs.list().length,
          llm,
          conversations: ctx.conversation.list().length,
          conversation: ctx.conversation.get('ses_demo') !== undefined,
        }
      },
    }))
  },
}
