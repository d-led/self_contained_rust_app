import { describe, expect, it } from "vitest";

import { createCounterApp, type WebSocketClient } from "./app";

type Sent = { type: "get" | "inc" | "dec" };

function makeFakeWebSocket() {
  let openHandler: (() => void) | null = null;
  let closeHandler: (() => void) | null = null;
  let errorHandler: (() => void) | null = null;
  let messageHandler: ((text: string) => void) | null = null;

  let open = false;
  const sent: Sent[] = [];

  const api: WebSocketClient = {
    isOpen: () => open,
    send: (msg) => sent.push(msg),
    onOpen: (fn) => (openHandler = fn),
    onClose: (fn) => (closeHandler = fn),
    onError: (fn) => (errorHandler = fn),
    onMessage: (fn) => (messageHandler = fn),
  };

  return {
    api,
    sent,
    fireOpen: () => {
      open = true;
      openHandler?.();
    },
    fireMessage: (payload: { count: number }) => {
      messageHandler?.(JSON.stringify(payload));
    },
    fireClose: () => {
      open = false;
      closeHandler?.();
    },
    fireError: () => {
      open = false;
      errorHandler?.();
    },
  };
}

describe("counter UI", () => {
  it("requests current count on websocket connect and renders server updates", () => {
    document.body.innerHTML = `<div id="root"></div>`;
    const root = document.querySelector("#root") as HTMLElement;
    const ws = makeFakeWebSocket();

    createCounterApp({
      root,
      makeWebSocket: () => ws.api,
      httpPost: async () => {
        throw new Error("http should not be used when websocket is open");
      },
    });

    ws.fireOpen();
    expect(ws.sent).toEqual([{ type: "get" }]);

    ws.fireMessage({ count: 41 });
    expect(root.querySelector("#count")?.textContent).toBe("41");
  });

  it("falls back to HTTP when websocket is down", async () => {
    document.body.innerHTML = `<div id="root"></div>`;
    const root = document.querySelector("#root") as HTMLElement;
    const ws = makeFakeWebSocket();

    let count = 0;
    const httpPost = async (path: "/api/inc" | "/api/dec") => {
      if (path === "/api/inc") count += 1;
      if (path === "/api/dec") count -= 1;
      return { count };
    };

    createCounterApp({
      root,
      makeWebSocket: () => ws.api,
      httpPost,
    });

    ws.fireError();

    (root.querySelector("#inc") as HTMLButtonElement).click();
    await Promise.resolve();
    expect(root.querySelector("#count")?.textContent).toBe("1");

    (root.querySelector("#dec") as HTMLButtonElement).click();
    await Promise.resolve();
    expect(root.querySelector("#count")?.textContent).toBe("0");
  });
});
