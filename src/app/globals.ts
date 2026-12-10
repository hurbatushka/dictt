import * as React from "react";
import * as ReactDOM from "react-dom";
import * as ReactDOMClient from "react-dom/client";

// Direcby (bundle.js) берёт React из window.
const w = window as unknown as Record<string, unknown>;
// plain mutable copies: the bundle's react shim writes into these objects, and an
// ES module namespace (what a production build gives) is read-only
w.React = { ...React };
w.ReactDOM = { ...ReactDOM, ...ReactDOMClient };
