export type SdkErrorKind =
  | 'http'
  | 'serialization'
  | 'api'
  | 'auth'
  | 'websocket'
  | 'invalid_signature'
  | 'invalid_input'
  | 'rate_limited'
  | 'logging'
  | 'timeout';

export interface SdkError extends Error {
  kind: SdkErrorKind;
}

export function classifyError(error: Error, kind: SdkErrorKind): SdkError {
  return Object.assign(error, { kind });
}

export function invalidInput(error: Error): SdkError {
  return classifyError(error, 'invalid_input');
}
