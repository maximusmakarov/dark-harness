(function () {
  var token = new URLSearchParams(location.search).get("token") || "";
  var modules = window.__DSHR_MODULES__ || {};
  var React = window.React;
  var ReactDOM = modules["react-dom/client"];
  var ui = modules["@deepseek-ai/dsh-client-ui-primitives"];
  if (!React || !ReactDOM || !ui) {
    document.body.textContent = "next shell: official runtime unavailable";
    return;
  }
  var h = React.createElement;
  function api(path) {
    return fetch(path, { headers: { Authorization: "Bearer " + token } }).then(function (response) {
      if (!response.ok) throw new Error("HTTP " + response.status);
      return response.json();
    });
  }
  var codeLabels = { copyLabel: "Copy", copiedLabel: "Copied" };
  function codeBlock(text, lang) {
    return h(ui.CodeBlock, { code: text, lang: lang, copyLabel: codeLabels.copyLabel, copiedLabel: codeLabels.copiedLabel });
  }
  function renderBlocks(message) {
    var content = message && Array.isArray(message.content) ? message.content : [];
    return content.map(function (block, index) {
      if (typeof block === "string") {
        return h(ui.MarkdownText, { key: index, text: block, labels: { code: codeLabels, footnotes: "" } });
      }
      if (!block || typeof block !== "object") return null;
      if (block.type === "text" && typeof block.text === "string") {
        return h(ui.MarkdownText, { key: index, text: block.text, labels: { code: codeLabels, footnotes: "" } });
      }
      if (block.type === "tool_use") {
        return h("div", { key: index, className: "next-tool-use" },
          h("div", { style: { fontSize: "11px", color: "var(--dsw-alias-label-tertiary, #999)" } }, "tool · " + (block.name || "")),
          codeBlock(JSON.stringify(block.input || {}, null, 2), "json")
        );
      }
      if (block.type === "tool_result") {
        var output = typeof block.content === "string" ? block.content : JSON.stringify(block.content, null, 2);
        return codeBlock(output, "text");
      }
      return null;
    });
  }
  function App() {
    var sessionsState = React.useState([]);
    var sessions = sessionsState[0], setSessions = sessionsState[1];
    var selectedState = React.useState(null);
    var selected = selectedState[0], setSelected = selectedState[1];
    var messagesState = React.useState([]);
    var messages = messagesState[0], setMessages = messagesState[1];
    var errorState = React.useState("");
    var error = errorState[0], setError = errorState[1];
    React.useEffect(function () {
      api("/v1/sessions").then(function (data) {
        var list = (data && data.sessions) || [];
        setSessions(list);
        if (list.length > 0) setSelected(list[0].id);
      }).catch(function (failure) { setError(String(failure)); });
    }, []);
    React.useEffect(function () {
      if (!selected) return;
      api("/v1/sessions/" + encodeURIComponent(selected)).then(function (data) {
        setMessages((data && data.messages) || []);
      }).catch(function (failure) { setError(String(failure)); });
    }, [selected]);
    return h("div", { id: "next-app", "data-dshr-next": "1", style: { display: "flex", height: "100vh" } },
      h("aside", { style: { width: "260px", borderRight: "1px solid var(--dsw-alias-border-l3, #444)", padding: "12px", overflow: "auto" } },
        h("div", { style: { fontWeight: 600, marginBottom: "8px" } }, "Sessions"),
        sessions.map(function (session) {
          return h(ui.Button, {
            key: session.id,
            size: "sm",
            variant: session.id === selected ? "primary" : "ghost",
            onClick: function () { setSelected(session.id); },
            style: { display: "block", width: "100%", marginBottom: "4px", textAlign: "left" },
          }, session.title || session.model || session.id);
        })
      ),
      h("main", { style: { flex: 1, padding: "16px", overflow: "auto" } },
        h("h1", { style: { fontSize: "18px", margin: "0 0 4px" } }, "dshr · official ui-primitives"),
        h("p", { style: { margin: "0 0 12px", color: "var(--dsw-alias-label-tertiary, #999)" } }, "React 19 prototype shell"),
        error ? h("p", { style: { color: "var(--dsw-alias-state-error-primary, #ef4444)" } }, error) : null,
        (function () {
          var demo = new URLSearchParams(location.search).get("demo");
          var list = messages.slice();
          if (demo === "tool") {
            list.push({ role: "assistant", content: [
              { type: "tool_use", name: "bash", input: { command: "echo demo" } },
              { type: "tool_result", content: "demo output" },
            ]});
          }
          return list.map(function (message, index) {
            return h("div", { key: index, style: { margin: "10px 0" } },
              h("div", { style: { fontSize: "11px", color: "var(--dsw-alias-label-tertiary, #999)" } }, message.role || ""),
              renderBlocks(message)
            );
          });
        })()
      )
    );
  }
  ReactDOM.createRoot(document.getElementById("root")).render(h(App));
})();
