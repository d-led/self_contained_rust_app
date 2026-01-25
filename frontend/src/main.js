import "./style.css";

import { createCounterApp } from "./app.js";

const root = document.querySelector("#app");

function makeWebSocket() {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const socket = new WebSocket(`${scheme}://${location.host}/ws`);

  return {
    isOpen: () => socket.readyState === WebSocket.OPEN,
    send: (msg) => socket.send(JSON.stringify(msg)),
    onOpen: (fn) => socket.addEventListener("open", fn),
    onClose: (fn) => socket.addEventListener("close", fn),
    onError: (fn) => socket.addEventListener("error", fn),
    onMessage: (fn) =>
      socket.addEventListener("message", (event) => fn(event.data))
  };
}

async function httpPost(path) {
  const resp = await fetch(path, { method: "POST" });
  if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
  return await resp.json();
}

createCounterApp({ root, makeWebSocket, httpPost });

