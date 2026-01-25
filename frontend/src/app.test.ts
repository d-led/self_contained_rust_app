import { describe, expect, it } from "vitest";

import { createCounterController, type WebSocketClient } from "./app";

type Sent = { type: "get" | "inc" | "dec" };

function makeFakeWebSocket() {
  let openHandler: (() => void) | null = null;
  let closeHandler: (() => void) | null = null;
  let errorHandler: (() => void) | null = null;
  let messageHandler: ((text: string) => void) | null = null;

  let open = false;
  const sent: Sent[] = [];
  let connectCalls = 0;

  const api: WebSocketClient = {
    connect: () => {
      connectCalls += 1;
    },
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
    connectCalls: () => connectCalls,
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
    const ws = makeFakeWebSocket();
    let countText = "0";

    let incHandler: () => void | Promise<void> = () => {
      throw new Error("inc handler not registered");
    };
    let decHandler: () => void | Promise<void> = () => {
      throw new Error("dec handler not registered");
    };

    createCounterController({
      makeWebSocket: () => ws.api,
      httpPost: async () => {
        throw new Error("http should not be used when websocket is open");
      },
      ui: {
        setCount: (count) => {
          countText = String(count);
        },
        setTransport: () => {},
        onInc: (fn) => {
          incHandler = fn;
        },
        onDec: (fn) => {
          decHandler = fn;
        },
      },
    });

    ws.fireOpen();
    expect(ws.sent).toEqual([{ type: "get" }]);

    ws.fireMessage({ count: 41 });
    expect(countText).toBe("41");

    // prove wiring: buttons are connected
    expect(() => incHandler()).not.toThrow();
    expect(() => decHandler()).not.toThrow();
  });

  it("falls back to HTTP when websocket is down", async () => {
    const ws = makeFakeWebSocket();

    let count = 0;
    let countText = "0";
    let transportText = "";
    let incHandler: () => void | Promise<void> = () => {
      throw new Error("inc handler not registered");
    };
    let decHandler: () => void | Promise<void> = () => {
      throw new Error("dec handler not registered");
    };
    const httpPost = async (path: "/api/inc" | "/api/dec") => {
      if (path === "/api/inc") count += 1;
      if (path === "/api/dec") count -= 1;
      return { count };
    };

    createCounterController({
      makeWebSocket: () => ws.api,
      httpPost,
      ui: {
        setCount: (c) => {
          countText = String(c);
        },
        setTransport: (t) => {
          transportText = t;
        },
        onInc: (fn) => {
          incHandler = fn;
        },
        onDec: (fn) => {
          decHandler = fn;
        },
      },
    });

    ws.fireError();
    expect(transportText).toBe("http fallback");

    await incHandler();
    expect(countText).toBe("1");
    expect(ws.connectCalls()).toBe(1);

    await decHandler();
    expect(countText).toBe("0");
    expect(ws.connectCalls()).toBe(2);

    ws.fireOpen();
    expect(transportText).toBe("websocket");
  });
});
