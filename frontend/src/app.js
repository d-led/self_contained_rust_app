function render(root) {
  root.innerHTML = `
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

  return {
    countEl: root.querySelector("#count"),
    transportEl: root.querySelector("#transport"),
    incBtn: root.querySelector("#inc"),
    decBtn: root.querySelector("#dec")
  };
}

function safeJsonParse(text) {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

export function createCounterApp({
  root,
  makeWebSocket,
  httpPost,
  onTransportChange
}) {
  const ui = render(root);
  const setCount = (count) => {
    ui.countEl.textContent = String(count);
  };
  const setTransport = (text) => {
    ui.transportEl.textContent = text;
    onTransportChange?.(text);
  };

  const ws = makeWebSocket();

  ws.onOpen(() => {
    setTransport("websocket");
    ws.send({ type: "get" });
  });

  ws.onMessage((text) => {
    const payload = safeJsonParse(text);
    if (payload && typeof payload.count === "number") setCount(payload.count);
  });

  const onWsDown = () => setTransport("http fallback");
  ws.onClose(onWsDown);
  ws.onError(onWsDown);

  ui.incBtn.addEventListener("click", async () => {
    if (ws.isOpen()) {
      ws.send({ type: "inc" });
      return;
    }
    const { count } = await httpPost("/api/inc");
    setCount(count);
  });

  ui.decBtn.addEventListener("click", async () => {
    if (ws.isOpen()) {
      ws.send({ type: "dec" });
      return;
    }
    const { count } = await httpPost("/api/dec");
    setCount(count);
  });

  return {
    getCountText: () => ui.countEl.textContent,
    clickInc: () => ui.incBtn.click(),
    clickDec: () => ui.decBtn.click()
  };
}

