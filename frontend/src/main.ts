import "./style.css";

import { createCounterApp, type WebSocketClient } from "./app";

const root = document.querySelector("#app");
if (!root) throw new Error("Missing #app root element");

function makeWebSocket(): WebSocketClient {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const socket = new WebSocket(`${scheme}://${location.host}/ws`);

  return {
    isOpen: () => socket.readyState === WebSocket.OPEN,
    send: (msg) => socket.send(JSON.stringify(msg)),
    onOpen: (fn) => socket.addEventListener("open", fn),
    onClose: (fn) => socket.addEventListener("close", fn),
    onError: (fn) => socket.addEventListener("error", fn),
    onMessage: (fn) =>
      socket.addEventListener("message", (event) => fn(String(event.data))),
  };
}

async function httpPost(path: "/api/inc" | "/api/dec") {
  const resp = await fetch(path, { method: "POST" });
  if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
  return (await resp.json()) as { count: number };
}

createCounterApp({ root: root as HTMLElement, makeWebSocket, httpPost });
