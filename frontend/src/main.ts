import "./style.css";

import { createCounterApp, type WebSocketClient } from "./app";

const root = document.querySelector("#app");
if (!root) throw new Error("Missing #app root element");

type ReconnectPolicy = {
  minDelayMs: number;
  maxDelayMs: number;
  backoffFactor: number;
  jitterRatio: number; // 0..1
};

function computeReconnectDelayMs(
  attempt: number,
  policy: ReconnectPolicy,
): number {
  const exp =
    policy.minDelayMs * Math.pow(policy.backoffFactor, Math.max(0, attempt));
  const clamped = Math.min(policy.maxDelayMs, Math.max(policy.minDelayMs, exp));
  const jitter = clamped * policy.jitterRatio;
  const randomized = clamped - jitter + Math.random() * (2 * jitter);
  return Math.round(randomized);
}

function createReconnectingWebSocketClient(url: string): WebSocketClient {
  const policy: ReconnectPolicy = {
    minDelayMs: 250,
    maxDelayMs: 10_000,
    backoffFactor: 2,
    jitterRatio: 0.2,
  };

  let socket: WebSocket | null = null;
  let reconnectAttempt = 0;
  let reconnectTimer: number | null = null;

  const openHandlers = new Set<() => void>();
  const closeHandlers = new Set<() => void>();
  const errorHandlers = new Set<() => void>();
  const messageHandlers = new Set<(text: string) => void>();

  const notify = <T extends unknown[]>(
    handlers: Set<(...args: T) => void>,
    ...args: T
  ) => {
    handlers.forEach((h) => h(...args));
  };

  const isOpen = () => socket?.readyState === WebSocket.OPEN;
  const isConnecting = () => socket?.readyState === WebSocket.CONNECTING;

  const clearReconnectTimer = () => {
    if (reconnectTimer === null) return;
    window.clearTimeout(reconnectTimer);
    reconnectTimer = null;
  };

  const scheduleReconnect = () => {
    if (isOpen() || isConnecting()) return;
    if (reconnectTimer !== null) return;

    const delay = computeReconnectDelayMs(reconnectAttempt, policy);
    reconnectAttempt += 1;
    reconnectTimer = window.setTimeout(() => {
      reconnectTimer = null;
      connect();
    }, delay);
  };

  const attach = (ws: WebSocket) => {
    ws.addEventListener("open", () => {
      reconnectAttempt = 0;
      clearReconnectTimer();
      notify(openHandlers);
    });

    ws.addEventListener("message", (event) => {
      notify(messageHandlers, String(event.data));
    });

    ws.addEventListener("close", () => {
      notify(closeHandlers);
      scheduleReconnect();
    });

    ws.addEventListener("error", () => {
      notify(errorHandlers);
      scheduleReconnect();
    });
  };

  const connect = () => {
    if (isOpen() || isConnecting()) return;
    clearReconnectTimer();

    socket = new WebSocket(url);
    attach(socket);
  };

  // Connect immediately (preserves current behavior).
  connect();

  return {
    connect,
    isOpen,
    send: (msg) => {
      if (!isOpen() || socket === null) {
        throw new Error("WebSocket is not open");
      }
      socket.send(JSON.stringify(msg));
    },
    onOpen: (fn) => void openHandlers.add(fn),
    onClose: (fn) => void closeHandlers.add(fn),
    onError: (fn) => void errorHandlers.add(fn),
    onMessage: (fn) => void messageHandlers.add(fn),
  };
}

function makeWebSocket(): WebSocketClient {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const url = `${scheme}://${location.host}/ws`;
  return createReconnectingWebSocketClient(url);
}

async function httpPost(path: "/api/inc" | "/api/dec") {
  const resp = await fetch(path, { method: "POST" });
  if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
  return (await resp.json()) as { count: number };
}

createCounterApp({ root: root as HTMLElement, makeWebSocket, httpPost });
