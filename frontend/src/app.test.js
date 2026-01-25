import { describe, expect, it } from "vitest";
import { createCounterApp } from "./app.js";

function makeFakeWebSocket() {
  let openHandler = () => {};
  let closeHandler = () => {};
  let errorHandler = () => {};
  let messageHandler = () => {};
  let open = false;
  const sent = [];

  return {
    api: {
      isOpen: () => open,
      send: (msg) => sent.push(msg),
      onOpen: (fn) => (openHandler = fn),
      onClose: (fn) => (closeHandler = fn),
      onError: (fn) => (errorHandler = fn),
      onMessage: (fn) => (messageHandler = fn)
    },
    sent,
    fireOpen: () => {
      open = true;
      openHandler();
    },
    fireMessage: (payload) => messageHandler(JSON.stringify(payload)),
    fireClose: () => {
      open = false;
      closeHandler();
    },
    fireError: () => {
      open = false;
      errorHandler();
    }
  };
}

describe("counter UI", () => {
  it("requests current count on websocket connect and renders server updates", () => {
    document.body.innerHTML = `<div id="root"></div>`;
    const root = document.querySelector("#root");
    const ws = makeFakeWebSocket();

    createCounterApp({
      root,
      makeWebSocket: () => ws.api,
      httpPost: async () => {
        throw new Error("http should not be used when websocket is open");
      }
    });

    ws.fireOpen();
    expect(ws.sent).toEqual([{ type: "get" }]);

    ws.fireMessage({ count: 41 });
    expect(root.querySelector("#count").textContent).toBe("41");
  });

  it("falls back to HTTP when websocket is down", async () => {
    document.body.innerHTML = `<div id="root"></div>`;
    const root = document.querySelector("#root");
    const ws = makeFakeWebSocket();

    let count = 0;
    const httpPost = async (path) => {
      if (path === "/api/inc") count += 1;
      if (path === "/api/dec") count -= 1;
      return { count };
    };

    createCounterApp({
      root,
      makeWebSocket: () => ws.api,
      httpPost
    });

    ws.fireError(); // mark websocket as down

    root.querySelector("#inc").click();
    await Promise.resolve(); // allow async handler to run
    expect(root.querySelector("#count").textContent).toBe("1");

    root.querySelector("#dec").click();
    await Promise.resolve();
    expect(root.querySelector("#count").textContent).toBe("0");
  });
});

