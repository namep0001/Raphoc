(() => {
  const $ = (id) => document.getElementById(id);
  const translations = {
    fa: {
      dir: "rtl", subtitle: "برنامه‌نویسی دیداری", document: "پرونده", fresh: "تازه", open: "گشودن", save: "ذخیره",
      palette: "افزودن گره", flow: "جریان برنامه", data: "داده و محاسبه", actions: "کنش‌ها",
      event: "رویداد آغاز", branch: "شرط", loop: "حلقه", variable: "خواندن متغیر", setVariable: "نوشتن متغیر", operator: "عملگر ریاضی",
      literal: "مقدار ثابت", call: "فراخوانی تابع", return: "بازگرداندن",
      help: "برای پیوند دادن گره‌ها، خروجی را برگزینید و سپس ورودی سازگار را بزنید.",
      canvasHint: "گره‌ها را بکشید و به هم پیوند دهید", emptyTitle: "برنامه‌ات را بساز",
      emptyDescription: "برای افزودن نخستین گره، یکی از گزینه‌های سمت راست را برگزین.",
      inspector: "ویژگی‌های گره", noSelection: "گرهی برگزیده نشده",
      noSelectionText: "برای دیدن و ویرایش ویژگی‌ها، یک گره را برگزین.",
      symbol: "نام یا نماد", label: "برچسب نمایشی", apply: "اعمال تغییرات",
      note: "گره‌ها و پیوندها در قالب پروندهٔ گراف ذخیره می‌شوند. اجرای برنامه هنوز به مترجم کامل نیاز دارد.",
      ready: "آماده", noEdges: "بدون پیوند", nodeCount: "گره", edgeCount: "پیوند",
      eventTitle: "هنگام آغاز", branchTitle: "بررسی شرط", loopTitle: "تکرار", variableTitle: "خواندن متغیر",
      operatorTitle: "محاسبه", literalTitle: "مقدار ثابت", callTitle: "فراخوانی", returnTitle: "بازگرداندن",
      exec: "جریان اجرا", value: "مقدار", left: "چپ", right: "راست", condition: "شرط",
      true: "درست", false: "نادرست", input: "ورودی", output: "خروجی",
      selectOutput: "اکنون ورودی سازگار را برگزینید.", connected: "پیوند ساخته شد.",
      incompatible: "گونهٔ ورودی و خروجی سازگار نیست.", saved: "پرونده ذخیره شد.",
      loaded: "پرونده بارگذاری شد.", deleted: "گره پاک شد.", deleteNode: "پاک کردن گره", invalidGraph: "پروندهٔ گراف معتبر نیست.", invalidValue: "مقدار واردشده معتبر نیست.", newGraph: "برنامهٔ تازه ساخته شد.",
      selectNode: "یک گره را برای ویرایش برگزینید.", zoom: "بزرگ‌نمایی",
      literalValue: "مقدار", variableName: "نام متغیر", functionName: "نام تابع",
      valueType: "گونهٔ مقدار", typeNumber: "عدد", typeBoolean: "درست‌نما", typeText: "رشته"
    },
    en: {
      dir: "ltr", subtitle: "Visual programming", document: "Document", fresh: "New", open: "Open", save: "Save",
      palette: "Add node", flow: "Program flow", data: "Data and math", actions: "Actions",
      event: "Start event", branch: "Branch", loop: "Loop", variable: "Get variable", setVariable: "Set variable", operator: "Math operator",
      literal: "Literal value", call: "Call function", return: "Return",
      help: "Connect nodes by selecting an output pin, then a compatible input pin.",
      canvasHint: "Drag nodes and connect their pins", emptyTitle: "Build your program",
      emptyDescription: "Choose a node from the palette to add the first step.",
      inspector: "Node properties", noSelection: "No node selected",
      noSelectionText: "Select a node to inspect and edit its properties.",
      symbol: "Name or symbol", label: "Display label", apply: "Apply changes",
      note: "Nodes and connections are saved as a graph document. Execution requires the full compiler.",
      ready: "Ready", noEdges: "No connections", nodeCount: "nodes", edgeCount: "connections",
      eventTitle: "On Start", branchTitle: "Check condition", loopTitle: "Repeat", variableTitle: "Get variable",
      operatorTitle: "Math operation", literalTitle: "Literal", callTitle: "Call function", returnTitle: "Return",
      exec: "Execution", value: "Value", left: "Left", right: "Right", condition: "Condition",
      true: "True", false: "False", input: "Input", output: "Output",
      selectOutput: "Now select a compatible input pin.", connected: "Connection created.",
      incompatible: "The input and output types do not match.", saved: "Graph saved.",
      loaded: "Graph loaded.", deleted: "Node deleted.", deleteNode: "Delete node", invalidGraph: "The graph document is invalid.", invalidValue: "Enter a valid value for this type.", newGraph: "New graph created.",
      selectNode: "Select a node to edit it.", zoom: "Zoom",
      literalValue: "Value", variableName: "Variable name", functionName: "Function name",
      valueType: "Value type", typeNumber: "Number", typeBoolean: "Boolean", typeText: "Text"
    }
  };

  const definitions = {
    event: { symbol: "رویداد.آغاز", fa: "هنگام آغاز", en: "On Start", badge: "↳",
      pins: [{id:"exec",dir:"out",type:"exec",label:"exec"}] },
    branch: { symbol: "شرط", fa: "بررسی شرط", en: "Check condition", badge: "◇",
      pins: [{id:"exec",dir:"in",type:"exec",label:"exec"},{id:"condition",dir:"in",type:"bool",label:"condition"},{id:"true",dir:"out",type:"exec",label:"true"},{id:"false",dir:"out",type:"exec",label:"false"},{id:"next",dir:"out",type:"exec",label:"next"}] },
    loop: { symbol: "حلقه", fa: "تکرار", en: "Repeat", badge: "↻",
      pins: [{id:"exec",dir:"in",type:"exec",label:"exec"},{id:"condition",dir:"in",type:"bool",label:"condition"},{id:"body",dir:"out",type:"exec",label:"body"},{id:"done",dir:"out",type:"exec",label:"done"}] },
    "variable.set": { symbol: "سرعت", fa: "نوشتن متغیر", en: "Set variable", badge: "x=",
      pins: [{id:"exec",dir:"in",type:"exec",label:"exec"},{id:"value",dir:"in",type:"number",label:"value"},{id:"next",dir:"out",type:"exec",label:"next"}] },
    "variable.get": { symbol: "سرعت", fa: "خواندن متغیر", en: "Get variable", badge: "x",
      pins: [{id:"value",dir:"out",type:"number",label:"value"}] },
    operator: { symbol: "*", fa: "محاسبه", en: "Math operation", badge: "×",
      pins: [{id:"left",dir:"in",type:"number",label:"left"},{id:"right",dir:"in",type:"number",label:"right"},{id:"value",dir:"out",type:"number",label:"value"}] },
    literal: { symbol: "۵", fa: "مقدار ثابت", en: "Literal", badge: "#",
      pins: [{id:"value",dir:"out",type:"number",label:"value"}] },
    call: { symbol: "حرکت", fa: "فراخوانی", en: "Call function", badge: "ƒ",
      pins: [{id:"exec",dir:"in",type:"exec",label:"exec"},{id:"next",dir:"out",type:"exec",label:"next"}] },
    return: { symbol: "بازگردان", fa: "بازگرداندن", en: "Return", badge: "↗",
      pins: [{id:"exec",dir:"in",type:"exec",label:"exec"},{id:"value",dir:"in",type:"any",label:"value"}] }
  };

  let locale = "fa";
  let graph = { formatVersion: 1, sourceLanguage: "fa", name: "برنامه تازه", nodes: [], connections: [], variables: [], metadata: { editor: "Raphoc Visual", locale: "fa" } };
  let selected = null;
  let pending = null;
  let drag = null;
  let zoom = 1;
  let nextId = 1;

  function t(key) { return translations[locale][key] || key; }
  function formatZoom() {
    const value = String(Math.round(zoom * 100));
    return locale === "fa" ? value.replace(/\d/g, digit => "۰۱۲۳۴۵۶۷۸۹"[Number(digit)]) + "٪" : value + "%";
  }
  function kindLabel(kind) { return t(kind.replace(".", "_")) || kind; }
  function nodeTitle(node) {
    const d = definitions[node.kind];
    if (!d) return node.kind;
    return locale === "fa" ? d.fa : d.en;
  }
  function pinLabel(pin) {
    const map = { exec: "exec", value: "value", left: "left", right: "right", condition: "condition", true: "true", false: "false", body: "body", done: "done", next: "next" };
    const k = map[pin.label] || pin.label;
    return t(k);
  }
  function graphPinType(type) {
    const value = String(type || "any").toLowerCase();
    if (["int", "integer", "float", "double", "number", "long", "short", "byte"].includes(value)) return "number";
    if (["bool", "boolean"].includes(value)) return "bool";
    if (["string", "text", "char", "character"].includes(value)) return "string";
    return value === "exec" ? "exec" : "any";
  }

  function nodePins(node) {
    const def = definitions[node.kind];
    if (!def) return [];
    if (node.kind === "literal" || node.kind === "variable.get") {
      const declaredType = node.kind === "literal" ? (node.data?.valueType || "number") : (node.data?.type || "number");
      return [{ id: "value", dir: "out", type: graphPinType(declaredType), label: "value" }];
    }
    if (node.kind === "variable.set") {
      return [
        { id: "exec", dir: "in", type: "exec", label: "exec" },
        { id: "value", dir: "in", type: graphPinType(node.data?.type || "number"), label: "value" },
        { id: "next", dir: "out", type: "exec", label: "next" }
      ];
    }
    if (node.kind === "operator") {
      const inputType = graphPinType(node.data?.inputType || "number");
      const outputType = graphPinType(node.data?.outputType || node.data?.inputType || "number");
      return [
        { id: "left", dir: "in", type: inputType, label: "left" },
        { id: "right", dir: "in", type: inputType, label: "right" },
        { id: "value", dir: "out", type: outputType, label: "value" }
      ];
    }
    if (node.kind === "call") {
      const parameterTypes = Array.isArray(node.data?.parameterTypes) ? node.data.parameterTypes : [];
      const parameterNames = Array.isArray(node.data?.parameterNames) ? node.data.parameterNames : [];
      const pins = [{ id: "exec", dir: "in", type: "exec", label: "exec" }];
      parameterTypes.forEach((type, index) => {
        const name = parameterNames[index] || "arg" + index;
        pins.push({ id: name, dir: "in", type: graphPinType(type), label: name });
      });
      if (node.data?.returnType && node.data.returnType !== "void") {
        pins.push({ id: "value", dir: "out", type: graphPinType(node.data.returnType), label: "value" });
      }
      pins.push({ id: "next", dir: "out", type: "exec", label: "next" });
      return pins;
    }
    return def.pins;
  }
  function createNode(kind, x, y) {
    const def = definitions[kind];
    const id = "node-" + nextId++;
    return {
      id, kind, symbol: def.symbol,
      position: { x, y },
      data: { label: "", value: kind === "literal" ? 5 : undefined, valueType: "number",
        ...(kind === "call" ? { parameterTypes: ["number"], parameterNames: ["arg0"] } : {}) }
    };
  }
  function addNode(kind) {
    const offset = graph.nodes.length * 24;
    const node = createNode(kind, 90 + offset, 90 + offset);
    graph.nodes.push(node);
    selected = node.id;
    render();
    setStatus(t("selectNode"));
  }
  function selectedNode() { return graph.nodes.find(n => n.id === selected) || null; }
  function setStatus(message) { $("status-message").textContent = message; }

  function applyLocale() {
    const tr = translations[locale];
    document.documentElement.lang = locale;
    document.documentElement.dir = tr.dir;
    document.body.dir = tr.dir;
    $("zoom-reset").textContent = formatZoom();
    $("delete-node").title = tr.deleteNode;
    const ids = {
      "editor-subtitle":"subtitle","document-label":"document","new-graph":"fresh","open-graph":"open","save-graph":"save",
      "palette-title":"palette","group-flow":"flow","group-data":"data","group-actions":"actions",
      "add-event":"event","add-branch":"branch","add-loop":"loop","add-variable":"variable","add-variable-set":"setVariable","add-operator":"operator",
      "add-literal":"literal","add-call":"call","add-return":"return","palette-help":"help",
      "canvas-hint":"canvasHint","empty-title":"emptyTitle","empty-description":"emptyDescription",
      "inspector-title":"inspector","inspector-empty-title":"noSelection","inspector-empty-description":"noSelectionText",
      "symbol-label":"symbol","label-label":"label","apply-inspector":"apply","inspector-note":"note"
    };
    Object.entries(ids).forEach(([id,key]) => { if ($(id)) $(id).textContent = tr[key]; });
    $("graph-name").value = graph.name;
    render();
  }

  function pinElement(nodeId, pin, direction) {
    const button = document.createElement("button");
    button.className = "pin " + (direction === "out" ? "output" : "") + (pin.type === "exec" ? " exec" : "") + (pending && pending.nodeId === nodeId && pending.pinId === pin.id ? " pending" : "");
    button.type = "button";
    button.dataset.nodeId = nodeId;
    button.dataset.pinId = pin.id;
    button.dataset.direction = direction;
    button.dataset.pinType = pin.type;
    button.title = pinLabel(pin);
    button.addEventListener("click", (event) => {
      event.stopPropagation();
      handlePinClick(button);
    });
    return button;
  }

  function renderNode(node) {
    const def = definitions[node.kind];
    const el = document.createElement("article");
    el.className = "node" + (node.id === selected ? " selected" : "");
    el.style.left = node.position.x + "px";
    el.style.top = node.position.y + "px";
    el.dataset.nodeId = node.id;

    const header = document.createElement("div");
    header.className = "node-header";
    const badge = document.createElement("span");
    badge.className = "node-badge";
    badge.textContent = def.badge;
    const title = document.createElement("span");
    title.textContent = nodeTitle(node);
    header.append(badge, title);
    header.addEventListener("pointerdown", (event) => startDrag(event, node));
    el.append(header);

    const body = document.createElement("div");
    body.className = "node-body";
    const symbol = document.createElement("div");
    symbol.className = "node-symbol";
    symbol.textContent = node.symbol;
    body.append(symbol);
    if (node.data?.label) {
      const caption = document.createElement("div");
      caption.className = "node-caption";
      caption.textContent = node.data.label;
      body.append(caption);
    }
    if (node.kind === "literal") {
      const value = document.createElement("span");
      value.textContent = String(node.data.value ?? 5);
      body.append(value);
    }
    el.append(body);

    const pins = nodePins(node);
    if (pins.length) {
      const pinWrap = document.createElement("div");
      pinWrap.className = "node-pins";
      pins.forEach(pin => {
        const row = document.createElement("div");
        row.className = "pin-row";
        const label = document.createElement("span");
        label.textContent = pinLabel(pin);
        const point = pinElement(node.id, pin, pin.dir);
        if (pin.dir === "in") row.append(point, label);
        else row.append(label, point);
        pinWrap.append(row);
      });
      el.append(pinWrap);
    }
    el.addEventListener("click", () => { selected = node.id; render(); });
    return el;
  }

  function pinCenter(nodeId, pinId, direction) {
    const pin = document.querySelector('.pin[data-node-id="' + nodeId + '"][data-pin-id="' + pinId + '"][data-direction="' + direction + '"]');
    if (!pin) return null;
    const canvasRect = $("canvas").getBoundingClientRect();
    const rect = pin.getBoundingClientRect();
    return { x: (rect.left + rect.width/2 - canvasRect.left + $("canvas").scrollLeft) / zoom,
      y: (rect.top + rect.height/2 - canvasRect.top + $("canvas").scrollTop) / zoom };
  }

  function drawConnections() {
    const svg = $("connections");
    svg.innerHTML = "";
    svg.setAttribute("width", "1600");
    svg.setAttribute("height", "1200");
    graph.connections.forEach(connection => {
      const from = pinCenter(connection.fromNode, connection.fromPin, "out");
      const to = pinCenter(connection.toNode, connection.toPin, "in");
      if (!from || !to) return;
      const bend = Math.max(50, Math.abs(to.x - from.x) * .45);
      const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
      path.setAttribute("d", `M ${from.x} ${from.y} C ${from.x+bend} ${from.y}, ${to.x-bend} ${to.y}, ${to.x} ${to.y}`);
      const sourceNode = graph.nodes.find(n => n.id === connection.fromNode);
      const type = sourceNode ? nodePins(sourceNode).find(p => p.id === connection.fromPin)?.type : null;
      path.setAttribute("class", "edge" + (type === "exec" ? " exec" : ""));
      svg.append(path);
    });
    $("connection-status").textContent = graph.connections.length + " " + t("edgeCount");
  }

  function renderInspector() {
    const node = selectedNode();
    $("inspector-empty").hidden = !!node;
    $("inspector-content").hidden = !node;
    $("selected-kind").textContent = node ? nodeTitle(node) : "—";
    if (!node) return;
    $("node-symbol").value = node.symbol || "";
    $("node-label").value = node.data?.label || "";
    const extra = $("node-extra");
    extra.innerHTML = "";
    if (node.kind === "variable.get" || node.kind === "variable.set") {
      const typeLabel = document.createElement("label");
      typeLabel.className = "field-label";
      typeLabel.textContent = t("valueType");
      const typeSelect = document.createElement("select");
      typeSelect.id = "variable-type";
      typeSelect.className = "field-input";
      [[ "number", t("typeNumber") ], [ "bool", t("typeBoolean") ], [ "string", t("typeText") ]].forEach(([value, label]) => {
        const option = document.createElement("option");
        option.value = value;
        option.textContent = label;
        typeSelect.append(option);
      });
      typeSelect.value = node.data.type || "number";
      extra.append(typeLabel, typeSelect);
    }
    if (node.kind === "literal") {
      const typeLabel = document.createElement("label");
      typeLabel.className = "field-label";
      typeLabel.textContent = t("valueType");
      const typeSelect = document.createElement("select");
      typeSelect.id = "literal-type";
      typeSelect.className = "field-input";
      [["number",t("typeNumber")],["bool",t("typeBoolean")],["string",t("typeText")]].forEach(([value,label]) => {
        const option = document.createElement("option");
        option.value = value; option.textContent = label;
        typeSelect.append(option);
      });
      typeSelect.value = node.data.valueType || "number";
      const label = document.createElement("label");
      label.className = "field-label";
      label.textContent = t("literalValue");
      const input = document.createElement("input");
      input.id = "literal-value";
      input.className = "field-input";
      input.value = node.data.value ?? 5;
      extra.append(typeLabel, typeSelect, label, input);
    }
  }

  function render() {
    $("graph-name").value = graph.name;
    $("nodes-layer").innerHTML = "";
    graph.nodes.forEach(node => $("nodes-layer").append(renderNode(node)));
    $("empty-state").hidden = graph.nodes.length > 0;
    $("node-count").textContent = graph.nodes.length + " " + t("nodeCount");
    renderInspector();
    drawConnections();
  }

  function handlePinClick(button) {
    const info = {
      nodeId: button.dataset.nodeId,
      pinId: button.dataset.pinId,
      direction: button.dataset.direction,
      type: button.dataset.pinType
    };
    if (info.direction === "out") {
      pending = info;
      render();
      setStatus(t("selectOutput"));
      return;
    }
    if (!pending) {
      setStatus(t("selectOutput"));
      return;
    }
    if (pending.nodeId === info.nodeId || (pending.type !== info.type && pending.type !== "any" && info.type !== "any")) {
      setStatus(t("incompatible"));
      return;
    }
    graph.connections = graph.connections.filter(c => !(c.toNode === info.nodeId && c.toPin === info.pinId));
    graph.connections.push({ fromNode: pending.nodeId, fromPin: pending.pinId, toNode: info.nodeId, toPin: info.pinId });
    pending = null;
    render();
    setStatus(t("connected"));
  }

  function startDrag(event, node) {
    if (event.button !== 0) return;
    selected = node.id;
    const scale = zoom;
    drag = { id: node.id, startX: event.clientX, startY: event.clientY, x: node.position.x, y: node.position.y, scale };
    event.currentTarget.setPointerCapture(event.pointerId);
    renderInspector();
    document.addEventListener("pointermove", moveDrag);
    document.addEventListener("pointerup", stopDrag, { once: true });
  }
  function moveDrag(event) {
    if (!drag) return;
    const node = graph.nodes.find(n => n.id === drag.id);
    if (!node) return;
    node.position.x = Math.max(0, drag.x + (event.clientX - drag.startX) / drag.scale);
    node.position.y = Math.max(0, drag.y + (event.clientY - drag.startY) / drag.scale);
    const el = document.querySelector('.node[data-node-id="' + drag.id + '"]');
    if (el) {
      el.style.left = node.position.x + "px";
      el.style.top = node.position.y + "px";
    }
    drawConnections();
  }
  function stopDrag() {
    drag = null;
    document.removeEventListener("pointermove", moveDrag);
  }

  function saveGraph() {
    graph.name = $("graph-name").value || "Raphoc graph";
    graph.sourceLanguage = locale;
    graph.metadata = { ...(graph.metadata || {}), editor: "Raphoc Visual", locale };
    const blob = new Blob([JSON.stringify(graph, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = (graph.name.replace(/[^\p{L}\p{N}-]+/gu, "-") || "raphoc-graph") + ".raphocgraph";
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    setStatus(t("saved"));
  }
  function openGraph(file) {
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const loaded = JSON.parse(String(reader.result));
        if (!loaded || loaded.formatVersion !== 1 ||
            !["en", "fa", "mixed"].includes(loaded.sourceLanguage) ||
            !Array.isArray(loaded.nodes) || !Array.isArray(loaded.connections) ||
            (loaded.name !== undefined && typeof loaded.name !== "string") ||
            (loaded.variables !== undefined && !Array.isArray(loaded.variables)) ||
            (loaded.metadata !== undefined && (!loaded.metadata || typeof loaded.metadata !== "object" || Array.isArray(loaded.metadata)))) {
          throw new Error("invalid graph document");
        }
        const ids = new Set();
        for (const node of loaded.nodes) {
          if (!node || typeof node.id !== "string" || node.id.length === 0 || ids.has(node.id) ||
              !definitions[node.kind] ||
              (node.symbol !== undefined && typeof node.symbol !== "string") ||
              !node.position || !Number.isFinite(node.position.x) || !Number.isFinite(node.position.y) ||
              (node.data !== undefined && (!node.data || typeof node.data !== "object" || Array.isArray(node.data)))) {
            throw new Error("invalid node");
          }
          node.data = node.data || {};
          if (node.data?.label !== undefined && typeof node.data.label !== "string") {
            throw new Error("invalid node label");
          }
          if (node.kind === "call") {
            const parameterTypes = node.data?.parameterTypes ?? [];
            let parameterNames = node.data?.parameterNames ?? [];
            if (!Array.isArray(parameterTypes) ||
                parameterTypes.some(type => typeof type !== "string" || type.trim() === "" || type === "void") ||
                !Array.isArray(parameterNames)) {
              throw new Error("invalid call signature");
            }
            if (parameterNames.length === 0 && parameterTypes.length > 0) {
              node.data = { ...(node.data || {}), parameterNames: parameterTypes.map((_, index) => "arg" + index) };
              parameterNames = node.data.parameterNames;
            }
            if (parameterNames.length !== parameterTypes.length ||
                parameterNames.some(name => typeof name !== "string" || name.trim() === "" || ["exec", "next", "value"].includes(name)) ||
                new Set(parameterNames).size !== parameterNames.length ||
                (node.data?.returnType !== undefined &&
                  (typeof node.data.returnType !== "string" || node.data.returnType.trim() === ""))) {
              throw new Error("invalid call signature");
            }
          }
          if (node.kind === "operator") {
            for (const key of ["inputType", "outputType"]) {
              if (node.data?.[key] !== undefined &&
                  (typeof node.data[key] !== "string" || node.data[key].trim() === "")) {
                throw new Error("invalid operator type");
              }
            }
          }
          if (node.kind === "variable.get" && node.data?.type !== undefined &&
              (typeof node.data.type !== "string" || node.data.type.trim() === "")) {
            throw new Error("invalid variable type");
          }
          if (["literal", "variable.get"].includes(node.kind)) {
            if (node.data?.valueType !== undefined &&
                (typeof node.data.valueType !== "string" || node.data.valueType.trim() === "")) {
              throw new Error("invalid node value type");
            }
            if (node.data?.numericType !== undefined &&
                (node.data.valueType !== "number" ||
                 !["number", "int", "float", "double"].includes(node.data.numericType))) {
              throw new Error("invalid numeric literal type");
            }
            const valueType = node.data?.valueType || "number";
            if (!["number", "bool", "string"].includes(valueType)) throw new Error("invalid node value type");
            if (node.kind === "literal") {
              const value = node.data?.value ?? (valueType === "number" ? 5 : valueType === "bool" ? false : "");
              const validValue = valueType === "number" ? typeof value === "number" && Number.isFinite(value) :
                valueType === "bool" ? typeof value === "boolean" : typeof value === "string";
              if (!validValue) throw new Error("invalid literal value");
            }
          }
          ids.add(node.id);
        }
        const nodesById = new Map(loaded.nodes.map(node => [node.id, node]));
        const occupiedInputs = new Set();
        for (const edge of loaded.connections) {
          if (!edge || !ids.has(edge.fromNode) || !ids.has(edge.toNode) ||
              edge.fromNode === edge.toNode ||
              typeof edge.fromPin !== "string" || typeof edge.toPin !== "string") {
            throw new Error("invalid connection");
          }
          const sourceNode = nodesById.get(edge.fromNode);
          const targetNode = nodesById.get(edge.toNode);
          const sourcePin = nodePins(sourceNode).find(pin => pin.id === edge.fromPin && pin.dir === "out");
          const targetPin = nodePins(targetNode).find(pin => pin.id === edge.toPin && pin.dir === "in");
          if (!sourcePin || !targetPin ||
              (sourcePin.type !== targetPin.type && sourcePin.type !== "any" && targetPin.type !== "any")) {
            throw new Error("invalid connection pins or types");
          }
          const inputKey = edge.toNode + ":" + edge.toPin;
          if (occupiedInputs.has(inputKey)) throw new Error("input pin has multiple connections");
          occupiedInputs.add(inputKey);
        }
        graph = { ...loaded, variables: loaded.variables || [], metadata: loaded.metadata || {} };
        locale = loaded.sourceLanguage === "en" ? "en" : "fa";
        $("locale-select").value = locale;
        selected = null;
        pending = null;
        nextId = graph.nodes.reduce((max, n) => Math.max(max, Number((n.id.match(/\d+$/) || [0])[0])), 0) + 1;
        applyLocale();
        setStatus(t("loaded"));
      } catch {
        setStatus(t("invalidGraph"));
      }
    };
    reader.readAsText(file);
  }

  function deleteSelected() {
    if (!selected) return;
    graph.nodes = graph.nodes.filter(n => n.id !== selected);
    graph.connections = graph.connections.filter(c => c.fromNode !== selected && c.toNode !== selected);
    selected = null;
    pending = null;
    render();
    setStatus(t("deleted"));
  }

  function newGraph() {
    graph = { formatVersion: 1, sourceLanguage: locale, name: locale === "fa" ? "برنامه تازه" : "New graph", nodes: [], connections: [], variables: [], metadata: { editor: "Raphoc Visual", locale } };
    selected = null; pending = null; nextId = 1;
    render();
    setStatus(t("newGraph"));
  }

  document.querySelectorAll(".palette-button").forEach(button => button.addEventListener("click", () => addNode(button.dataset.kind)));
  $("locale-select").addEventListener("change", event => {
    locale = event.target.value;
    graph.sourceLanguage = locale;
    graph.metadata.locale = locale;
    applyLocale();
  });
  $("graph-name").addEventListener("input", event => { graph.name = event.target.value; });
  $("new-graph").addEventListener("click", newGraph);
  $("open-graph").addEventListener("click", () => $("file-input").click());
  $("file-input").addEventListener("change", event => { if (event.target.files[0]) openGraph(event.target.files[0]); event.target.value = ""; });
  $("save-graph").addEventListener("click", saveGraph);
  $("delete-node").addEventListener("click", deleteSelected);
  $("apply-inspector").addEventListener("click", () => {
    const node = selectedNode();
    if (!node) return;
    const nextSymbol = $("node-symbol").value;
    const nextData = { ...(node.data || {}), label: $("node-label").value };
    if ($("literal-type")) {
      nextData.valueType = $("literal-type").value;
      if (nextData.valueType !== "number") delete nextData.numericType;
      else if (!["number", "int", "float", "double"].includes(nextData.numericType)) nextData.numericType = "number";
    }
    if ($("variable-type")) nextData.type = $("variable-type").value;
    if ($("literal-value")) {
      const type = nextData.valueType || "number";
      const rawValue = $("literal-value").value;
      if (type === "number") {
        const numericValue = rawValue.trim() === "" ? NaN : Number(rawValue);
        if (!Number.isFinite(numericValue)) {
          setStatus(t("invalidValue"));
          return;
        }
        nextData.value = numericValue;
      } else if (type === "bool") {
        if (rawValue !== "true" && rawValue !== "false") {
          setStatus(t("invalidValue"));
          return;
        }
        nextData.value = rawValue === "true";
      } else {
        nextData.value = rawValue;
      }
    }
    node.symbol = nextSymbol;
    node.data = nextData;
    render();
  });
  $("zoom-in").addEventListener("click", () => { zoom = Math.min(1.6, zoom + .1); $("nodes-layer").style.transform = "scale(" + zoom + ")"; $("nodes-layer").style.transformOrigin = "0 0"; $("connections").style.transform = "scale(" + zoom + ")"; $("connections").style.transformOrigin = "0 0"; $("zoom-reset").textContent = formatZoom(); });
  $("zoom-out").addEventListener("click", () => { zoom = Math.max(.6, zoom - .1); $("nodes-layer").style.transform = "scale(" + zoom + ")"; $("nodes-layer").style.transformOrigin = "0 0"; $("connections").style.transform = "scale(" + zoom + ")"; $("connections").style.transformOrigin = "0 0"; $("zoom-reset").textContent = formatZoom(); });
  $("zoom-reset").addEventListener("click", () => { zoom = 1; $("nodes-layer").style.transform = ""; $("connections").style.transform = ""; $("zoom-reset").textContent = formatZoom(); });
  document.addEventListener("keydown", event => { if ((event.key === "Delete" || event.key === "Backspace") && !["INPUT","TEXTAREA"].includes(document.activeElement.tagName)) deleteSelected(); });
  window.addEventListener("resize", drawConnections);

  applyLocale();
})();
