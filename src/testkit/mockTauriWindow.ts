class MockWindowHandle {
  async setAlwaysOnTop(_next: boolean): Promise<void> {
    return;
  }
}

const handle = new MockWindowHandle();

export function getCurrentWindow(): MockWindowHandle {
  return handle;
}

