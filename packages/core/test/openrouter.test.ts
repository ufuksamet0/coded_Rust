import { describe, expect, it } from 'vitest';
import { loadConfig } from '../src/config.js';
import { contextWindowFor, MODEL_CATALOG, parseModelRef } from '../src/models.js';
import { createProvider } from '../src/providers/index.js';
import type { ProviderEvent } from '../src/types.js';

function sseResponse(chunks: string[]): Response {
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      const encoder = new TextEncoder();
      for (const chunk of chunks) controller.enqueue(encoder.encode(chunk));
      controller.close();
    },
  });
  return new Response(body, {
    status: 200,
    headers: { 'content-type': 'text/event-stream' },
  });
}

describe('OpenRouter', () => {
  it('is registered by default with the OpenAI wire protocol', () => {
    const config = loadConfig({ workspace: process.cwd(), skipFiles: true });
    const provider = config.providers.openrouter;
    expect(provider).toBeDefined();
    expect(provider?.type).toBe('openai');
    expect(provider?.baseURL).toBe('https://openrouter.ai/api/v1');
  });

  it('keeps the vendor prefix in model refs', () => {
    expect(parseModelRef('openrouter/anthropic/claude-sonnet-4.5')).toEqual({
      provider: 'openrouter',
      model: 'anthropic/claude-sonnet-4.5',
    });
  });

  it('ships a curated catalog with real context windows', () => {
    const sonnet = MODEL_CATALOG.find(
      (model) => model.provider === 'openrouter' && model.id === 'anthropic/claude-sonnet-4.5',
    );
    expect(sonnet?.contextWindow).toBe(200_000);
    expect(contextWindowFor('openrouter', 'anthropic/claude-sonnet-4.5', {})).toBe(200_000);
    // Unknown OpenRouter ids still work; they just fall back to the default budget.
    expect(contextWindowFor('openrouter', 'vendor/unknown', {})).toBe(128_000);
  });

  it('asks for OPENROUTER_API_KEY when no key is set', () => {
    expect(() =>
      createProvider('openrouter', { type: 'openai', baseURL: 'https://openrouter.ai/api/v1' }),
    ).toThrowError(/OPENROUTER_API_KEY/);
  });

  it('streams text, tools and usage through the OpenAI-compatible endpoint', async () => {
    const seen: Array<{ url: string; body: Record<string, unknown>; auth?: string }> = [];
    const fetchStub = (async (input: string | URL | Request, init?: RequestInit) => {
      seen.push({
        url: String(input),
        body: JSON.parse(String(init?.body ?? '{}')) as Record<string, unknown>,
        auth: (init?.headers as Record<string, string> | undefined)?.authorization,
      });
      return sseResponse([
        'data: {"choices":[{"delta":{"content":"Hel"},"finish_reason":null}]}\n\n',
        'data: {"choices":[{"delta":{"content":"lo"},"finish_reason":null}]}\n\n',
        'data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"call_1","function":{"name":"read_file","arguments":"{\\"path\\":\\"a.ts\\"}"}}]},"finish_reason":"tool_calls"}]}\n\n',
        'data: {"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":3}}\n\n',
        'data: [DONE]\n\n',
      ]);
    }) as unknown as typeof fetch;

    const provider = createProvider(
      'openrouter',
      { type: 'openai', apiKey: 'sk-or-test', baseURL: 'https://openrouter.ai/api/v1' },
      fetchStub,
    );

    const events: ProviderEvent[] = [];
    for await (const event of provider.stream({
      system: 'You are Coded.',
      messages: [{ role: 'user', content: 'hi' }],
      tools: [],
      model: 'anthropic/claude-sonnet-4.5',
    })) {
      events.push(event);
    }

    expect(seen).toHaveLength(1);
    expect(seen[0]?.url).toBe('https://openrouter.ai/api/v1/chat/completions');
    expect(seen[0]?.auth).toBe('Bearer sk-or-test');
    expect(seen[0]?.body.model).toBe('anthropic/claude-sonnet-4.5');
    expect(seen[0]?.body.stream_options).toEqual({ include_usage: true });

    const text = events
      .filter((event): event is Extract<ProviderEvent, { type: 'text' }> => event.type === 'text')
      .map((event) => event.delta)
      .join('');
    expect(text).toBe('Hello');
    expect(events.some((event) => event.type === 'tool-call' && event.call.name === 'read_file')).toBe(
      true,
    );
    expect(events.find((event) => event.type === 'usage')?.usage).toEqual({
      inputTokens: 12,
      outputTokens: 3,
    });
    expect(events.at(-1)).toEqual({ type: 'done', stopReason: 'tool_calls' });
  });
});
