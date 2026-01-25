type ClientCommand = { type: "get" | "inc" | "dec" };
type CounterPayload = { count: number };

export type WebSocketClient = {
  connect: () => void;
  isOpen: () => boolean;
  send: (msg: ClientCommand) => void;
  onOpen: (fn: () => void) => void;
  onClose: (fn: () => void) => void;
  onError: (fn: () => void) => void;
  onMessage: (fn: (text: string) => void) => void;
};

type UiAdapter = {
  setCount: (count: number) => void;
  setTransport: (text: string) => void;
  onInc: (fn: () => void | Promise<void>) => void;
  onDec: (fn: () => void | Promise<void>) => void;
};

export type CreateCounterControllerDeps = {
  makeWebSocket: () => WebSocketClient;
  httpPost: (path: "/api/inc" | "/api/dec") => Promise<CounterPayload>;
  ui: UiAdapter;
};

export type CreateCounterAppDeps = {
  root: HTMLElement;
  makeWebSocket: () => WebSocketClient;
  httpPost: (path: "/api/inc" | "/api/dec") => Promise<CounterPayload>;
  onTransportChange?: (text: string) => void;
};

type RenderedUi = {
  countEl: HTMLElement;
  transportEl: HTMLElement;
  incBtn: HTMLButtonElement;
  decBtn: HTMLButtonElement;
};

function render(root: HTMLElement): RenderedUi {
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
    <div class="footer">
      <a
        class="github-link"
        href="https://github.com/d-led/self_contained_rust_app"
        target="_blank"
        rel="noreferrer"
        aria-label="View source on GitHub"
        title="View source on GitHub"
      >
        <svg
          class="github-icon"
          viewBox="0 0 16 16"
          width="20"
          height="20"
          aria-hidden="true"
        >
          <path
            fill="currentColor"
            d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8Z"
          />
        </svg>
      </a>
    </div>
  `;

  const countEl = root.querySelector("#count");
  const transportEl = root.querySelector("#transport");
  const incBtn = root.querySelector("#inc");
  const decBtn = root.querySelector("#dec");

  if (!countEl || !transportEl || !incBtn || !decBtn) {
    throw new Error("UI elements not found");
  }

  return {
    countEl: countEl as HTMLElement,
    transportEl: transportEl as HTMLElement,
    incBtn: incBtn as HTMLButtonElement,
    decBtn: decBtn as HTMLButtonElement,
  };
}

function safeJsonParse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

function isCounterPayload(value: unknown): value is CounterPayload {
  if (!value || typeof value !== "object") return false;
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const v = value as any;
  return typeof v.count === "number";
}

export function createCounterController({
  makeWebSocket,
  httpPost,
  ui,
}: CreateCounterControllerDeps) {
  const ws = makeWebSocket();

  ws.onOpen(() => {
    ui.setTransport("websocket");
    ws.send({ type: "get" });
  });

  ws.onMessage((text) => {
    const parsed = safeJsonParse(text);
    if (isCounterPayload(parsed)) ui.setCount(parsed.count);
  });

  const onWsDown = () => ui.setTransport("http fallback");
  ws.onClose(onWsDown);
  ws.onError(onWsDown);

  ui.onInc(async () => {
    if (ws.isOpen()) {
      ws.send({ type: "inc" });
      return;
    }
    const { count } = await httpPost("/api/inc");
    ui.setCount(count);
    ws.connect();
  });

  ui.onDec(async () => {
    if (ws.isOpen()) {
      ws.send({ type: "dec" });
      return;
    }
    const { count } = await httpPost("/api/dec");
    ui.setCount(count);
    ws.connect();
  });
}

export function createCounterApp({
  root,
  makeWebSocket,
  httpPost,
  onTransportChange,
}: CreateCounterAppDeps) {
  const ui = render(root);

  createCounterController({
    makeWebSocket,
    httpPost,
    ui: {
      setCount: (count) => {
        ui.countEl.textContent = String(count);
      },
      setTransport: (text) => {
        ui.transportEl.textContent = text;
        onTransportChange?.(text);
      },
      onInc: (fn) => {
        ui.incBtn.addEventListener("click", () => void fn());
      },
      onDec: (fn) => {
        ui.decBtn.addEventListener("click", () => void fn());
      },
    },
  });
}
