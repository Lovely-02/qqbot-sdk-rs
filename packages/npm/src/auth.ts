import { HttpClient } from '../native.js';
import type { BotApi } from './api';
import type { BotOptions } from './config';

export class AccessTokenManager {
  readonly #auth: BotApi['auth'];

  constructor(
    options: Pick<BotOptions, 'appId' | 'appSecret' | 'apiBaseUrl' | 'requestTimeoutMs'> & {
      httpClient?: HttpClient;
    },
  ) {
    const client = options.httpClient ?? new HttpClient({ timeoutMs: options.requestTimeoutMs });
    this.#auth = client.tokenManager(options.appId, options.appSecret, options.apiBaseUrl);
  }

  appId(): Promise<string> {
    return this.#auth.appId();
  }
  token(): Promise<string> {
    return this.#auth.token();
  }
  invalidate(): Promise<void> {
    return this.#auth.invalidate();
  }
}
