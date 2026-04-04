import { getMockBackend } from "./mockBackend";

export class Channel<T> {
  private readonly handler: (message: T) => void | Promise<void>;

  constructor(handler: (message: T) => void | Promise<void>) {
    this.handler = handler;
  }

  send(message: T): void {
    void this.handler(message);
  }
}

export async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return (await getMockBackend().invoke(command, args)) as T;
}

