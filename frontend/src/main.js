import "./style.css";

const app = document.querySelector("#app");

app.innerHTML = `
  <div class="card">
    <p class="title">Singleton counter (server-owned)</p>
    <div class="row">
      <button id="dec" aria-label="decrement">−</button>
      <div id="count" class="count">0</div>
      <button id="inc" aria-label="increment">+</button>
    </div>
    <div class="status">
      <span>Transport: <strong id="transport">connecting…</strong></span>
    </div>
  </div>
`;

const countEl = document.querySelector("#count");
const transportEl = document.querySelector("#transport");
const incBtn = document.querySelector("#inc");
const decBtn = document.querySelector("#dec");

function setCount(count) {
  countEl.textContent = String(count);
}

function setTransport(text) {
  transportEl.textContent = text;
}

async function post(path) {
  const resp = await fetch(path, { method: "POST" });
  if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
  return await resp.json();
}

function connectWebSocket() {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const ws = new WebSocket(`${scheme}://${location.host}/ws`);

  ws.addEventListener("open", () => {
    setTransport("websocket");
    ws.send(JSON.stringify({ type: "get" }));
  });

  ws.addEventListener("message", (event) => {
    try {
      const payload = JSON.parse(event.data);
      if (typeof payload.count === "number") setCount(payload.count);
    } catch {
      // ignore malformed messages
    }
  });

  ws.addEventListener("close", () => setTransport("http fallback"));
  ws.addEventListener("error", () => setTransport("http fallback"));

  return ws;
}

let ws = connectWebSocket();

incBtn.addEventListener("click", async () => {
  if (ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: "inc" }));
    return;
  }

  const { count } = await post("/api/inc");
  setCount(count);
});

decBtn.addEventListener("click", async () => {
  if (ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: "dec" }));
    return;
  }

  const { count } = await post("/api/dec");
  setCount(count);
});

window.addEventListener("focus", async () => {
  if (ws.readyState === WebSocket.CLOSED) {
    ws = connectWebSocket();
    return;
  }

  if (ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ type: "get" }));
});

