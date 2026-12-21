export type AiRequest = { task: string; input: Record<string, unknown> };
export type AiResponse = { output: Record<string, unknown>; provider: string };

/** Server-only future integration contract. Implementations must never expose credentials to clients. */
export interface AiProvider {
  generate(request: AiRequest): Promise<AiResponse>;
}
