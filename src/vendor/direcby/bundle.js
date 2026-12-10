/* @ds-bundle: {"format":4,"namespace":"Direcby","components":[{"name":"Accent"},{"name":"Accordion"},{"name":"AppCard"},{"name":"Attachment"},{"name":"AttachmentAdd"},{"name":"AudioBars"},{"name":"AudioClip"},{"name":"AudioOrb"},{"name":"AudioWave"},{"name":"Avatar"},{"name":"AvatarGroup"},{"name":"Badge"},{"name":"Button"},{"name":"Checkbox"},{"name":"Chip"},{"name":"Composer"},{"name":"ContextMenu"},{"name":"Count"},{"name":"Display"},{"name":"DropdownMenu"},{"name":"EmptyState"},{"name":"FeatureTile"},{"name":"Field"},{"name":"Footer"},{"name":"GenerateButton"},{"name":"IconArrowRight"},{"name":"IconAt"},{"name":"IconButton"},{"name":"IconCamera"},{"name":"IconCheck"},{"name":"IconChevronDown"},{"name":"IconChevronRight"},{"name":"IconClock"},{"name":"IconClose"},{"name":"IconCopy"},{"name":"IconDiamond"},{"name":"IconDownload"},{"name":"IconFlip"},{"name":"IconFolder"},{"name":"IconHeart"},{"name":"IconImage"},{"name":"IconInfo"},{"name":"IconMic"},{"name":"IconMinus"},{"name":"IconMore"},{"name":"IconPause"},{"name":"IconPencil"},{"name":"IconPlay"},{"name":"IconPlus"},{"name":"IconRatio"},{"name":"IconScreen"},{"name":"IconSearch"},{"name":"IconShare"},{"name":"IconSidebar"},{"name":"IconSliders"},{"name":"IconSpark"},{"name":"IconStop"},{"name":"IconTrash"},{"name":"IconUpload"},{"name":"IconVideo"},{"name":"IconVolume"},{"name":"IconWand"},{"name":"Input"},{"name":"Masonry"},{"name":"MediaCard"},{"name":"MenuCard"},{"name":"MenuCards"},{"name":"MenuColumns"},{"name":"MenuItem"},{"name":"MenuList"},{"name":"MenuPanel"},{"name":"MenuPromo"},{"name":"MicLevel"},{"name":"Modal"},{"name":"ModeSwitch"},{"name":"MonoLabel"},{"name":"NavBar"},{"name":"Notice"},{"name":"Option"},{"name":"ParamCard"},{"name":"PickList"},{"name":"Popover"},{"name":"PricingCard"},{"name":"Progress"},{"name":"ProgressRing"},{"name":"RatioPicker"},{"name":"Root"},{"name":"Row"},{"name":"SectionHeader"},{"name":"SendButton"},{"name":"Sidebar"},{"name":"SideGroup"},{"name":"SideItem"},{"name":"Skeleton"},{"name":"Slider"},{"name":"Spinner"},{"name":"Stepper"},{"name":"Switch"},{"name":"Tabs"},{"name":"Tag"},{"name":"Text"},{"name":"ToastProvider"},{"name":"Tooltip"},{"name":"VideoRecorder"},{"name":"VoiceRecorder"},{"name":"WorkspaceSwitcher"}]} */
"use strict";
var Direcby = (() => {
  var __create = Object.create;
  var __defProp = Object.defineProperty;
  var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
  var __getOwnPropNames = Object.getOwnPropertyNames;
  var __getProtoOf = Object.getPrototypeOf;
  var __hasOwnProp = Object.prototype.hasOwnProperty;
  var __esm = (fn, res, err) => function __init() {
    if (err) throw err[0];
    try {
      return fn && (res = (0, fn[__getOwnPropNames(fn)[0]])(fn = 0)), res;
    } catch (e) {
      throw err = [e], e;
    }
  };
  var __commonJS = (cb, mod) => function __require() {
    try {
      return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
    } catch (e) {
      throw mod = 0, e;
    }
  };
  var __export = (target, all) => {
    for (var name in all)
      __defProp(target, name, { get: all[name], enumerable: true });
  };
  var __copyProps = (to, from, except, desc) => {
    if (from && typeof from === "object" || typeof from === "function") {
      for (let key of __getOwnPropNames(from))
        if (!__hasOwnProp.call(to, key) && key !== except)
          __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
    }
    return to;
  };
  var __toESM = (mod, isNodeMode, target) => (target = mod != null ? __create(__getProtoOf(mod)) : {}, __copyProps(
    // If the importer is in node compatibility mode or this is not an ESM
    // file that has been converted to a CommonJS file using a Babel-
    // compatible transform (i.e. "__esModule" has not been set), then set
    // "default" to the CommonJS "module.exports" for node compatibility.
    isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target,
    mod
  ));
  var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);

  // <define:import.meta.env>
  var init_define_import_meta_env = __esm({
    "<define:import.meta.env>"() {
    }
  });

  // shim:react-shim
  var require_react_shim = __commonJS({
    "shim:react-shim"(exports, module) {
      init_define_import_meta_env();
      var R = window.React;
      function np(p, k) {
        var o = {};
        for (var x in p) if (x !== "children") o[x] = p[x];
        if (k !== void 0) o.key = k;
        return o;
      }
      function jsx40(t, p, k) {
        var c = p && p.children;
        return c === void 0 ? R.createElement(t, np(p, k)) : R.createElement(t, np(p, k), c);
      }
      function jsxs37(t, p, k) {
        return R.createElement.apply(R, [t, np(p, k)].concat(p.children));
      }
      module.exports = R;
      module.exports.jsx = jsx40;
      module.exports.jsxs = jsxs37;
      module.exports.jsxDEV = function(t, p, k, s) {
        return (s ? jsxs37 : jsx40)(t, p, k);
      };
      module.exports.Fragment = R.Fragment;
    }
  });

  // shim:react-dom-shim
  var require_react_dom_shim = __commonJS({
    "shim:react-dom-shim"(exports, module) {
      init_define_import_meta_env();
      var D = window.ReactDOM;
      var n = function() {
      };
      module.exports = Object.assign({ preload: n, preinit: n, preconnect: n, prefetchDNS: n, preloadModule: n, preinitModule: n }, D);
    }
  });

  // art-design-system/dist/index.js
  var index_exports = {};
  __export(index_exports, {
    Accent: () => Accent,
    Accordion: () => Accordion,
    AppCard: () => AppCard,
    Attachment: () => Attachment,
    AttachmentAdd: () => AttachmentAdd,
    AudioBars: () => AudioBars,
    AudioClip: () => AudioClip,
    AudioOrb: () => AudioOrb,
    AudioWave: () => AudioWave,
    Avatar: () => Avatar,
    AvatarGroup: () => AvatarGroup,
    Badge: () => Badge,
    Button: () => Button,
    Checkbox: () => Checkbox,
    Chip: () => Chip,
    Composer: () => Composer,
    ContextMenu: () => ContextMenu,
    Count: () => Count,
    Display: () => Display,
    DropdownMenu: () => DropdownMenu,
    EmptyState: () => EmptyState,
    FeatureTile: () => FeatureTile,
    Field: () => Field,
    Footer: () => Footer,
    GenerateButton: () => GenerateButton,
    IconArrowRight: () => IconArrowRight,
    IconAt: () => IconAt,
    IconButton: () => IconButton,
    IconCamera: () => IconCamera,
    IconCheck: () => IconCheck,
    IconChevronDown: () => IconChevronDown,
    IconChevronRight: () => IconChevronRight,
    IconClock: () => IconClock,
    IconClose: () => IconClose,
    IconCopy: () => IconCopy,
    IconDiamond: () => IconDiamond,
    IconDownload: () => IconDownload,
    IconFlip: () => IconFlip,
    IconFolder: () => IconFolder,
    IconHeart: () => IconHeart,
    IconImage: () => IconImage,
    IconInfo: () => IconInfo,
    IconMic: () => IconMic,
    IconMinus: () => IconMinus,
    IconMore: () => IconMore,
    IconPause: () => IconPause,
    IconPencil: () => IconPencil,
    IconPlay: () => IconPlay,
    IconPlus: () => IconPlus,
    IconRatio: () => IconRatio,
    IconScreen: () => IconScreen,
    IconSearch: () => IconSearch,
    IconShare: () => IconShare,
    IconSidebar: () => IconSidebar,
    IconSliders: () => IconSliders,
    IconSpark: () => IconSpark,
    IconStop: () => IconStop,
    IconTrash: () => IconTrash,
    IconUpload: () => IconUpload,
    IconVideo: () => IconVideo,
    IconVolume: () => IconVolume,
    IconWand: () => IconWand,
    Input: () => Input,
    Masonry: () => Masonry,
    MediaCard: () => MediaCard,
    MenuCard: () => MenuCard,
    MenuCards: () => MenuCards,
    MenuColumns: () => MenuColumns,
    MenuItem: () => MenuItem,
    MenuList: () => MenuList,
    MenuPanel: () => MenuPanel,
    MenuPromo: () => MenuPromo,
    MicLevel: () => MicLevel,
    Modal: () => Modal,
    ModeSwitch: () => ModeSwitch,
    MonoLabel: () => MonoLabel,
    NavBar: () => NavBar,
    Notice: () => Notice,
    Option: () => Option,
    ParamCard: () => ParamCard,
    PickList: () => PickList,
    Popover: () => Popover,
    Portal: () => Portal,
    PricingCard: () => PricingCard,
    Progress: () => Progress,
    ProgressRing: () => ProgressRing,
    RatioPicker: () => RatioPicker,
    Root: () => Root,
    Row: () => Row,
    SectionHeader: () => SectionHeader,
    SendButton: () => SendButton,
    SideGroup: () => SideGroup,
    SideItem: () => SideItem,
    Sidebar: () => Sidebar,
    Skeleton: () => Skeleton,
    Slider: () => Slider,
    Spinner: () => Spinner,
    Stepper: () => Stepper,
    Switch: () => Switch,
    Tabs: () => Tabs,
    Tag: () => Tag,
    Text: () => Text,
    ToastProvider: () => ToastProvider,
    Tooltip: () => Tooltip,
    VideoRecorder: () => VideoRecorder,
    VoiceRecorder: () => VoiceRecorder,
    WorkspaceSwitcher: () => WorkspaceSwitcher,
    accents: () => accents,
    connectAnalyser: () => connectAnalyser,
    defaultAccent: () => defaultAccent,
    formatTime: () => formatTime,
    getAudioContext: () => getAudioContext,
    motion: () => motion,
    toBands: () => toBands,
    useAudioFrame: () => useAudioFrame,
    useHoverTrack: () => useHoverTrack,
    useListTrack: () => useListTrack,
    useMediaRecorder: () => useMediaRecorder,
    usePresence: () => usePresence,
    useToast: () => useToast
  });
  init_define_import_meta_env();
  var import_jsx_runtime = __toESM(require_react_shim(), 1);
  var import_react = __toESM(require_react_shim(), 1);
  var import_jsx_runtime2 = __toESM(require_react_shim(), 1);
  var import_react2 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime3 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime4 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime5 = __toESM(require_react_shim(), 1);
  var import_react3 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime6 = __toESM(require_react_shim(), 1);
  var import_react4 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime7 = __toESM(require_react_shim(), 1);
  var import_react5 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime8 = __toESM(require_react_shim(), 1);
  var import_react6 = __toESM(require_react_shim(), 1);
  var import_react7 = __toESM(require_react_shim(), 1);
  var import_react8 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime9 = __toESM(require_react_shim(), 1);
  var import_react9 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime10 = __toESM(require_react_shim(), 1);
  var import_react10 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime11 = __toESM(require_react_shim(), 1);
  var import_react11 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime12 = __toESM(require_react_shim(), 1);
  var import_react12 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime13 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime14 = __toESM(require_react_shim(), 1);
  var import_react13 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime15 = __toESM(require_react_shim(), 1);
  var import_react14 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime16 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime17 = __toESM(require_react_shim(), 1);
  var import_react15 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime18 = __toESM(require_react_shim(), 1);
  var import_react16 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime19 = __toESM(require_react_shim(), 1);
  var import_react17 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime20 = __toESM(require_react_shim(), 1);
  var import_react18 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime21 = __toESM(require_react_shim(), 1);
  var import_react19 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime22 = __toESM(require_react_shim(), 1);
  var import_react20 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime23 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime24 = __toESM(require_react_shim(), 1);
  var import_react21 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime25 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime26 = __toESM(require_react_shim(), 1);
  var import_react22 = __toESM(require_react_shim(), 1);
  var import_react23 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime27 = __toESM(require_react_shim(), 1);
  var import_react24 = __toESM(require_react_shim(), 1);
  var import_react25 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime28 = __toESM(require_react_shim(), 1);
  var import_react26 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime29 = __toESM(require_react_shim(), 1);
  var import_react27 = __toESM(require_react_shim(), 1);
  var import_react28 = __toESM(require_react_shim(), 1);
  var import_react29 = __toESM(require_react_shim(), 1);
  var import_react_dom = __toESM(require_react_dom_shim(), 1);
  var import_jsx_runtime30 = __toESM(require_react_shim(), 1);
  var import_react30 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime31 = __toESM(require_react_shim(), 1);
  var import_react31 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime32 = __toESM(require_react_shim(), 1);
  var import_react32 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime33 = __toESM(require_react_shim(), 1);
  var import_react33 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime34 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime35 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime36 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime37 = __toESM(require_react_shim(), 1);
  var import_react34 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime38 = __toESM(require_react_shim(), 1);
  var import_jsx_runtime39 = __toESM(require_react_shim(), 1);
  function Root({ accent, className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime.jsx)("div", { className: className ? `art-root ${className}` : "art-root", "data-accent": accent, ...rest, children });
  }
  function cx(...parts) {
    return parts.filter(Boolean).join(" ");
  }
  function classes(p) {
    return cx(
      "art-btn",
      `art-btn--${p.variant ?? "primary"}`,
      `art-btn--${p.size ?? "md"}`,
      p.press && "art-btn--press",
      p.loading && "art-btn--loading",
      p.fullWidth && "art-btn--full",
      p.className
    );
  }
  function Inner({ iconStart, iconEnd, loading, children }) {
    return /* @__PURE__ */ (0, import_jsx_runtime2.jsxs)(import_jsx_runtime2.Fragment, { children: [
      /* @__PURE__ */ (0, import_jsx_runtime2.jsxs)("span", { className: "art-btn__content", children: [
        iconStart,
        children,
        iconEnd
      ] }),
      loading && /* @__PURE__ */ (0, import_jsx_runtime2.jsx)("span", { className: "art-btn__spinner", "aria-hidden": "true", children: /* @__PURE__ */ (0, import_jsx_runtime2.jsx)("span", { className: "art-spinner" }) })
    ] });
  }
  var Button = (0, import_react.forwardRef)(function Button2(props, ref) {
    const { variant, size, press, loading, fullWidth, iconStart, iconEnd, children, className, ...rest } = props;
    const cls = classes({ variant, size, press, loading, fullWidth, className });
    const inner = /* @__PURE__ */ (0, import_jsx_runtime2.jsx)(Inner, { iconStart, iconEnd, loading, children });
    if (typeof rest.href === "string") {
      return /* @__PURE__ */ (0, import_jsx_runtime2.jsx)("a", { ref, className: cls, ...rest, children: inner });
    }
    const b = rest;
    return /* @__PURE__ */ (0, import_jsx_runtime2.jsx)(
      "button",
      {
        ref,
        type: b.type ?? "button",
        className: cls,
        "aria-busy": loading || void 0,
        ...b,
        disabled: b.disabled || loading,
        children: inner
      }
    );
  });
  var IconButton = (0, import_react.forwardRef)(function IconButton2({ icon, label, variant = "ghost", size = "md", round, className, type, ...rest }, ref) {
    return /* @__PURE__ */ (0, import_jsx_runtime2.jsx)(
      "button",
      {
        ref,
        type: type ?? "button",
        "aria-label": label,
        title: label,
        className: cx("art-btn", "art-icon-btn", `art-btn--${variant}`, `art-btn--${size}`, round && "art-btn--round", className),
        ...rest,
        children: icon
      }
    );
  });
  function make(name, d, fill = false) {
    const C = ({ size, className, style, ...rest }) => /* @__PURE__ */ (0, import_jsx_runtime3.jsx)(
      "svg",
      {
        viewBox: "0 0 24 24",
        width: size ?? "1em",
        height: size ?? "1em",
        style: size != null ? { width: size, height: size, ...style } : style,
        fill: fill ? "currentColor" : "none",
        stroke: fill ? "none" : "currentColor",
        strokeWidth: 1.75,
        strokeLinecap: "round",
        strokeLinejoin: "round",
        "aria-hidden": "true",
        focusable: "false",
        className: className ? `art-icon ${className}` : "art-icon",
        ...rest,
        children: d
      }
    );
    C.displayName = name;
    return C;
  }
  var IconChevronRight = make("IconChevronRight", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m9 6 6 6-6 6" }));
  var IconChevronDown = make("IconChevronDown", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m6 9 6 6 6-6" }));
  var IconArrowRight = make("IconArrowRight", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M5 12h14m-6-6 6 6-6 6" }));
  var IconPlus = make("IconPlus", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 5v14M5 12h14" }));
  var IconMinus = make("IconMinus", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M5 12h14" }));
  var IconCheck = make("IconCheck", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m5 12.5 4.5 4.5L19 7.5" }));
  var IconClose = make("IconClose", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M6 6l12 12M18 6 6 18" }));
  var IconSearch = make("IconSearch", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "11", cy: "11", r: "6.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m16 16 4 4" })
  ] }));
  var IconInfo = make("IconInfo", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "12", cy: "12", r: "8.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 11v5m0-8.5v.01" })
  ] }));
  var IconAt = make("IconAt", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "12", cy: "12", r: "3.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M15.5 12v1.5a2.5 2.5 0 0 0 5 0V12a8.5 8.5 0 1 0-3.4 6.8" })
  ] }));
  var IconImage = make("IconImage", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "3.5", y: "4.5", width: "17", height: "15", rx: "3" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "9", cy: "10", r: "1.6" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m20.5 15.5-4.5-4.5-8.5 8.5" })
  ] }));
  var IconVideo = make("IconVideo", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "3", y: "6", width: "13", height: "12", rx: "3" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m16 10.5 5-3v9l-5-3" })
  ] }));
  var IconPlay = make("IconPlay", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M8 5.5v13l10.5-6.5z" }), true);
  var IconHeart = make("IconHeart", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 19.5s-7.5-4.3-7.5-9.6A4.1 4.1 0 0 1 12 7.6a4.1 4.1 0 0 1 7.5 2.3c0 5.3-7.5 9.6-7.5 9.6z" }));
  var IconUpload = make("IconUpload", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 16V5m-4.5 4.5L12 5l4.5 4.5M5 19h14" }));
  var IconSliders = make("IconSliders", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M4 7h10m4 0h2M4 17h4m4 0h8M14 4.5v5M8 14.5v5" }));
  var IconSpark = make(
    "IconSpark",
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 2.5c.5 4.6 2.9 7 7.5 7.5-4.6.5-7 2.9-7.5 7.5-.5-4.6-2.9-7-7.5-7.5 4.6-.5 7-2.9 7.5-7.5zM19 15.5c.2 1.8 1.1 2.7 2.9 2.9-1.8.2-2.7 1.1-2.9 2.9-.2-1.8-1.1-2.7-2.9-2.9 1.8-.2 2.7-1.1 2.9-2.9z" }),
    true
  );
  var IconRatio = make("IconRatio", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "6.5", y: "4", width: "11", height: "16", rx: "2.5" }));
  var IconDiamond = make("IconDiamond", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M6.5 4.5h11l3 5-8.5 10-8.5-10z" }));
  var IconPencil = make("IconPencil", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m14.5 6 3.5 3.5M5 19l1-4.5L15.8 4.7a1.5 1.5 0 0 1 2.1 0l1.4 1.4a1.5 1.5 0 0 1 0 2.1L9.5 18 5 19z" }));
  var IconClock = make("IconClock", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "12", cy: "12", r: "8.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 7.5V12l3 2" })
  ] }));
  var IconVolume = make("IconVolume", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M4.5 9.5v5h3.5l5 4v-13l-5 4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11" }));
  var IconStop = make("IconStop", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "6.5", y: "6.5", width: "11", height: "11", rx: "2.5" }), true);
  var IconWand = make("IconWand", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m4.5 19.5 10-10M13 6l1.5-1.5M18 11l1.5-1.5M16.5 4v2M20 7.5h-2M12.5 7.5l4 4" }));
  var IconMic = make("IconMic", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "9", y: "3.5", width: "6", height: "11", rx: "3" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v2.5" })
  ] }));
  var IconPause = make("IconPause", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "7", y: "5.5", width: "3.5", height: "13", rx: "1.2" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "13.5", y: "5.5", width: "3.5", height: "13", rx: "1.2" })
  ] }), true);
  var IconTrash = make("IconTrash", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M5 7h14M10 7V5h4v2M7 7l.8 11.2A2 2 0 0 0 9.8 20h4.4a2 2 0 0 0 2-1.8L17 7M10.5 11v5M13.5 11v5" }));
  var IconSidebar = make("IconSidebar", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "3.5", y: "4.5", width: "17", height: "15", rx: "3.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M9.5 4.5v15" })
  ] }));
  var IconFlip = make("IconFlip", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M4.5 12a7.5 7.5 0 0 1 13-5.1M19.5 12a7.5 7.5 0 0 1-13 5.1M17.5 3.5v3.5H14M6.5 20.5V17H10" }));
  var IconScreen = make("IconScreen", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "3.5", y: "4.5", width: "17", height: "12", rx: "2.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M9 20h6M12 16.5V20" })
  ] }));
  var IconCamera = make("IconCamera", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "3.5", y: "6.5", width: "12", height: "11", rx: "2.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "m15.5 10.5 5-3v9l-5-3" })
  ] }));
  var IconMore = make("IconMore", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "6", cy: "12", r: "1.6" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "12", cy: "12", r: "1.6" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("circle", { cx: "18", cy: "12", r: "1.6" })
  ] }), true);
  var IconCopy = make("IconCopy", /* @__PURE__ */ (0, import_jsx_runtime3.jsxs)(import_jsx_runtime3.Fragment, { children: [
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("rect", { x: "8.5", y: "8.5", width: "11", height: "11", rx: "2.5" }),
    /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M15.5 8.5V6a1.5 1.5 0 0 0-1.5-1.5H6A1.5 1.5 0 0 0 4.5 6v8A1.5 1.5 0 0 0 6 15.5h2.5" })
  ] }));
  var IconDownload = make("IconDownload", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 4.5v11M7.5 11l4.5 4.5 4.5-4.5M5 19.5h14" }));
  var IconShare = make("IconShare", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M12 15V4.5M8 8.5l4-4 4 4M5.5 13v4.5a2 2 0 0 0 2 2h9a2 2 0 0 0 2-2V13" }));
  var IconFolder = make("IconFolder", /* @__PURE__ */ (0, import_jsx_runtime3.jsx)("path", { d: "M3.5 7.5a2 2 0 0 1 2-2h3.8l2 2h7.2a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" }));
  var GenerateButton = (0, import_react2.forwardRef)(function GenerateButton2({ label = "\u0421\u043E\u0437\u0434\u0430\u0442\u044C", cost, size = "lg", loading, className, disabled, type, ...rest }, ref) {
    return /* @__PURE__ */ (0, import_jsx_runtime4.jsxs)(
      "button",
      {
        ref,
        type: type ?? "button",
        className: cx("art-generate", size !== "lg" && `art-generate--${size}`, className),
        disabled: disabled || loading,
        "aria-busy": loading || void 0,
        ...rest,
        children: [
          /* @__PURE__ */ (0, import_jsx_runtime4.jsx)("span", { className: "art-generate__label", children: label }),
          (cost !== void 0 || loading) && /* @__PURE__ */ (0, import_jsx_runtime4.jsxs)("span", { className: "art-generate__cost", children: [
            loading ? /* @__PURE__ */ (0, import_jsx_runtime4.jsx)("span", { className: "art-spinner", style: { fontSize: 11 } }) : /* @__PURE__ */ (0, import_jsx_runtime4.jsx)(IconSpark, { className: "art-generate__spark" }),
            cost !== void 0 && /* @__PURE__ */ (0, import_jsx_runtime4.jsx)("span", { children: cost })
          ] })
        ]
      }
    );
  });
  function Badge({ tone = "accent", look = "solid", italic, className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime5.jsx)("span", { className: cx("art-badge", `art-badge--${look}`, `art-badge--${tone}`, italic && "art-badge--italic", className), ...rest, children });
  }
  function Count({ tone = "neutral", className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime5.jsx)("span", { className: cx("art-count", tone === "accent" && "art-count--accent", className), ...rest, children });
  }
  var Chip = (0, import_react3.forwardRef)(function Chip2({ variant = "fill", size = "md", icon, chevron, selected, className, children, type, ...rest }, ref) {
    return /* @__PURE__ */ (0, import_jsx_runtime6.jsxs)(
      "button",
      {
        ref,
        type: type ?? "button",
        "aria-pressed": selected === void 0 ? void 0 : selected,
        className: cx("art-chip", `art-chip--${variant}`, size !== "md" && `art-chip--${size}`, className),
        ...rest,
        children: [
          icon && /* @__PURE__ */ (0, import_jsx_runtime6.jsx)("span", { className: "art-chip__icon", children: icon }),
          children !== void 0 && /* @__PURE__ */ (0, import_jsx_runtime6.jsx)("span", { className: "art-chip__value", children }),
          chevron && /* @__PURE__ */ (0, import_jsx_runtime6.jsx)("span", { className: "art-chip__chevron", children: /* @__PURE__ */ (0, import_jsx_runtime6.jsx)(IconChevronRight, {}) })
        ]
      }
    );
  });
  var Input = (0, import_react4.forwardRef)(function Input2({ size = "md", icon, end, invalid, className, disabled, ...rest }, ref) {
    const local = (0, import_react4.useRef)(null);
    return /* @__PURE__ */ (0, import_jsx_runtime7.jsxs)(
      "label",
      {
        className: cx("art-input", size !== "md" && `art-input--${size}`, invalid && "art-input--invalid", disabled && "art-input--disabled", className),
        onMouseDown: (e) => {
          if (e.target === e.currentTarget) {
            e.preventDefault();
            local.current?.focus();
          }
        },
        children: [
          icon,
          /* @__PURE__ */ (0, import_jsx_runtime7.jsx)(
            "input",
            {
              ref: (el) => {
                local.current = el;
                if (typeof ref === "function") ref(el);
                else if (ref) ref.current = el;
              },
              className: "art-input__control",
              disabled,
              "aria-invalid": invalid || void 0,
              ...rest
            }
          ),
          end && /* @__PURE__ */ (0, import_jsx_runtime7.jsx)("span", { className: "art-input__end", children: end })
        ]
      }
    );
  });
  var Field = (0, import_react5.forwardRef)(function Field2({ label, tag, hint, aside, className, id, rows = 3, ...rest }, ref) {
    const auto = (0, import_react5.useId)();
    const fid = id ?? auto;
    return /* @__PURE__ */ (0, import_jsx_runtime8.jsxs)("div", { className: cx("art-field", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime8.jsxs)("div", { className: "art-field__head", children: [
        /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("label", { className: "art-field__label", htmlFor: fid, children: label }),
        tag && /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("span", { className: "art-field__tag", children: tag }),
        aside
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("textarea", { ref, id: fid, rows, className: "art-field__control", ...rest }),
      hint && /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("div", { className: "art-field__hint", children: hint })
    ] });
  });
  function Row({ label, caption, children, className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime8.jsxs)("div", { className: cx("art-row", className), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime8.jsxs)("span", { className: "art-row__label", children: [
        /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("span", { children: label }),
        caption && /* @__PURE__ */ (0, import_jsx_runtime8.jsx)("span", { className: "art-row__caption", children: caption })
      ] }),
      children
    ] });
  }
  function useControllable(value, defaultValue, onChange) {
    const [inner, setInner] = (0, import_react7.useState)(defaultValue);
    const controlled = value !== void 0;
    const current = controlled ? value : inner;
    const set = (0, import_react7.useCallback)(
      (v) => {
        if (!controlled) setInner(v);
        onChange?.(v);
      },
      [controlled, onChange]
    );
    return [current, set];
  }
  function useHoverTrack(axis = "x") {
    const [s, set] = (0, import_react8.useState)({ pos: 0, size: 0, visible: false, instant: true });
    const onItemEnter = (0, import_react8.useCallback)(
      (e) => {
        const el = e.currentTarget;
        const pos = axis === "x" ? el.offsetLeft : el.offsetTop;
        const size = axis === "x" ? el.offsetWidth : el.offsetHeight;
        set((p) => ({ pos, size, visible: true, instant: !p.visible }));
      },
      [axis]
    );
    const onLeave = (0, import_react8.useCallback)(() => set((p) => ({ ...p, visible: false })), []);
    (0, import_react8.useEffect)(() => {
      if (!(s.instant && s.visible)) return;
      let id2 = 0;
      const id1 = requestAnimationFrame(() => {
        id2 = requestAnimationFrame(() => set((p) => ({ ...p, instant: false })));
      });
      return () => {
        cancelAnimationFrame(id1);
        cancelAnimationFrame(id2);
      };
    }, [s.instant, s.visible]);
    const style = axis === "x" ? { "--x": `${s.pos}px`, "--w": `${s.size}px` } : { "--y": `${s.pos}px`, "--h": `${s.size}px` };
    const trackProps = {
      "data-visible": s.visible ? "true" : "false",
      "data-instant": s.instant ? "true" : "false",
      style
    };
    return { onItemEnter, onLeave, trackProps, visible: s.visible };
  }
  function useListTrack(selector) {
    const track = useHoverTrack("y");
    const { onItemEnter, onLeave } = track;
    const hit = (0, import_react8.useCallback)(
      (e) => {
        const box = e.currentTarget;
        const item = e.target.closest?.(selector);
        if (!item || !box.contains(item)) return;
        const r = item.getBoundingClientRect();
        const b = box.getBoundingClientRect();
        const fake = { currentTarget: { offsetTop: r.top - b.top + box.scrollTop, offsetHeight: r.height } };
        onItemEnter(fake);
      },
      [selector, onItemEnter]
    );
    return {
      listProps: {
        onMouseOver: hit,
        onFocus: hit,
        onMouseLeave: onLeave,
        onBlur: (e) => {
          if (!e.currentTarget.contains(e.relatedTarget)) onLeave();
        }
      },
      trackProps: track.trackProps
    };
  }
  function Tabs({
    items,
    value,
    defaultValue,
    onValueChange,
    variant = "underline",
    size = "md",
    track = true,
    className,
    ...aria
  }) {
    const [current, setCurrent] = useControllable(value, defaultValue ?? items[0]?.value ?? "", onValueChange);
    const refs = (0, import_react6.useRef)(/* @__PURE__ */ new Map());
    const listRef = (0, import_react6.useRef)(null);
    const hover = useHoverTrack();
    const [ind, setInd] = (0, import_react6.useState)({ x: 0, w: 0, ready: false });
    const measure = (0, import_react6.useCallback)(() => {
      const el = refs.current.get(current);
      if (!el) return;
      setInd((p) => ({ x: el.offsetLeft, w: el.offsetWidth, ready: p.ready || p.w > 0 }));
    }, [current]);
    (0, import_react6.useLayoutEffect)(() => {
      measure();
      const ro = new ResizeObserver(measure);
      if (listRef.current) ro.observe(listRef.current);
      return () => ro.disconnect();
    }, [measure]);
    (0, import_react6.useLayoutEffect)(() => {
      if (ind.w > 0 && !ind.ready) {
        const id = requestAnimationFrame(() => setInd((p) => ({ ...p, ready: true })));
        return () => cancelAnimationFrame(id);
      }
    }, [ind.w, ind.ready]);
    const enabled = items.filter((i) => !i.disabled);
    const onKey = (e) => {
      const idx = enabled.findIndex((i) => i.value === current);
      let next = -1;
      if (e.key === "ArrowRight") next = (idx + 1) % enabled.length;
      else if (e.key === "ArrowLeft") next = (idx - 1 + enabled.length) % enabled.length;
      else if (e.key === "Home") next = 0;
      else if (e.key === "End") next = enabled.length - 1;
      if (next < 0) return;
      e.preventDefault();
      const v = enabled[next].value;
      setCurrent(v);
      refs.current.get(v)?.focus();
    };
    return /* @__PURE__ */ (0, import_jsx_runtime9.jsxs)(
      "div",
      {
        ref: listRef,
        role: "tablist",
        className: cx("art-tabs", `art-tabs--${variant}`, size === "sm" && "art-tabs--sm", className),
        onMouseLeave: hover.onLeave,
        onKeyDown: onKey,
        ...aria,
        children: [
          track && /* @__PURE__ */ (0, import_jsx_runtime9.jsx)("span", { className: "art-tabs__track", "aria-hidden": "true", ...hover.trackProps }),
          /* @__PURE__ */ (0, import_jsx_runtime9.jsx)(
            "span",
            {
              className: "art-tabs__indicator",
              "aria-hidden": "true",
              "data-instant": ind.ready ? "false" : "true",
              style: { "--x": `${ind.x}px`, "--w": `${ind.w}px` }
            }
          ),
          items.map((it) => {
            const selected = it.value === current;
            return /* @__PURE__ */ (0, import_jsx_runtime9.jsxs)(
              "button",
              {
                ref: (el) => {
                  if (el) refs.current.set(it.value, el);
                  else refs.current.delete(it.value);
                },
                type: "button",
                role: "tab",
                "aria-selected": selected,
                tabIndex: selected ? 0 : -1,
                disabled: it.disabled,
                className: "art-tabs__tab",
                onMouseEnter: it.disabled ? void 0 : hover.onItemEnter,
                onClick: () => setCurrent(it.value),
                children: [
                  it.icon,
                  it.label
                ]
              },
              it.value
            );
          })
        ]
      }
    );
  }
  function Stepper({
    value,
    defaultValue = 1,
    onValueChange,
    min = 1,
    max = 4,
    step = 1,
    showMax = true,
    bare,
    disabled,
    className,
    ...aria
  }) {
    const [v, set] = useControllable(value, defaultValue, onValueChange);
    const prev = (0, import_react9.useRef)(v);
    const dir = v > prev.current ? "up" : v < prev.current ? "down" : void 0;
    prev.current = v;
    const change = (d) => set(Math.min(max, Math.max(min, v + d)));
    return /* @__PURE__ */ (0, import_jsx_runtime10.jsxs)("div", { className: cx("art-stepper", bare && "art-stepper--bare", className), role: "group", ...aria, children: [
      /* @__PURE__ */ (0, import_jsx_runtime10.jsx)("button", { type: "button", className: "art-stepper__btn", "aria-label": "\u041C\u0435\u043D\u044C\u0448\u0435", disabled: disabled || v <= min, onClick: () => change(-step), children: /* @__PURE__ */ (0, import_jsx_runtime10.jsx)(IconMinus, {}) }),
      /* @__PURE__ */ (0, import_jsx_runtime10.jsxs)("span", { className: "art-stepper__value", "aria-live": "polite", children: [
        /* @__PURE__ */ (0, import_jsx_runtime10.jsx)("span", { className: "art-stepper__num", "data-dir": dir, children: v }, v),
        showMax && /* @__PURE__ */ (0, import_jsx_runtime10.jsxs)("span", { className: "art-stepper__max", children: [
          "/",
          max
        ] })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime10.jsx)("button", { type: "button", className: "art-stepper__btn", "aria-label": "\u0411\u043E\u043B\u044C\u0448\u0435", disabled: disabled || v >= max, onClick: () => change(step), children: /* @__PURE__ */ (0, import_jsx_runtime10.jsx)(IconPlus, {}) })
    ] });
  }
  function Slider({
    value,
    defaultValue = 1,
    onValueChange,
    min = 0,
    max = 2,
    step = 0.1,
    label,
    format = (n) => n.toFixed(1),
    hideValue,
    disabled,
    className
  }) {
    const [v, set] = useControllable(value, defaultValue, onValueChange);
    const [drag, setDrag] = (0, import_react10.useState)(false);
    const area = (0, import_react10.useRef)(null);
    const thumb = (0, import_react10.useRef)(null);
    const clamp = (n) => {
      const s = Math.round((n - min) / step) * step + min;
      return Math.min(max, Math.max(min, Number(s.toFixed(6))));
    };
    const fromX = (clientX) => {
      const r = area.current.getBoundingClientRect();
      return clamp(min + (clientX - r.left) / r.width * (max - min));
    };
    const onDown = (e) => {
      if (disabled) return;
      e.currentTarget.setPointerCapture(e.pointerId);
      setDrag(true);
      set(fromX(e.clientX));
      thumb.current?.focus({ preventScroll: true });
    };
    const onMove = (e) => {
      if (drag) set(fromX(e.clientX));
    };
    const onUp = () => setDrag(false);
    const onKey = (e) => {
      const map = {
        ArrowRight: v + step,
        ArrowUp: v + step,
        ArrowLeft: v - step,
        ArrowDown: v - step,
        PageUp: v + step * 10,
        PageDown: v - step * 10,
        Home: min,
        End: max
      };
      if (e.key in map) {
        e.preventDefault();
        set(clamp(map[e.key]));
      }
    };
    const pct = (v - min) / (max - min) * 100;
    return /* @__PURE__ */ (0, import_jsx_runtime11.jsxs)("div", { className: cx("art-slider", disabled && "art-slider--disabled", className), "data-dragging": drag ? "true" : "false", children: [
      label && /* @__PURE__ */ (0, import_jsx_runtime11.jsx)("span", { className: "art-slider__label", children: label }),
      /* @__PURE__ */ (0, import_jsx_runtime11.jsxs)(
        "div",
        {
          ref: area,
          className: "art-slider__area",
          style: { "--p": `${pct}%` },
          onPointerDown: onDown,
          onPointerMove: onMove,
          onPointerUp: onUp,
          onPointerCancel: onUp,
          children: [
            /* @__PURE__ */ (0, import_jsx_runtime11.jsx)("span", { className: "art-slider__rail" }),
            /* @__PURE__ */ (0, import_jsx_runtime11.jsx)("span", { className: "art-slider__fill" }),
            /* @__PURE__ */ (0, import_jsx_runtime11.jsx)(
              "div",
              {
                ref: thumb,
                className: "art-slider__thumb",
                role: "slider",
                tabIndex: disabled ? -1 : 0,
                "aria-valuemin": min,
                "aria-valuemax": max,
                "aria-valuenow": v,
                "aria-valuetext": format(v),
                "aria-label": typeof label === "string" ? label : void 0,
                "aria-disabled": disabled || void 0,
                onKeyDown: onKey
              }
            )
          ]
        }
      ),
      !hideValue && /* @__PURE__ */ (0, import_jsx_runtime11.jsx)("span", { className: "art-slider__value", children: format(v) })
    ] });
  }
  var Switch = (0, import_react11.forwardRef)(function Switch2({ checked, defaultChecked = false, onCheckedChange, children, className, ...rest }, ref) {
    const [on, set] = useControllable(checked, defaultChecked, onCheckedChange);
    return /* @__PURE__ */ (0, import_jsx_runtime12.jsxs)("button", { ref, type: "button", role: "switch", "aria-checked": on, className: cx("art-switch", className), onClick: () => set(!on), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime12.jsx)("span", { className: "art-switch__track", children: /* @__PURE__ */ (0, import_jsx_runtime12.jsx)("span", { className: "art-switch__thumb" }) }),
      children
    ] });
  });
  var Checkbox = (0, import_react12.forwardRef)(function Checkbox2({ checked, defaultChecked = false, onCheckedChange, children, hint, className, ...rest }, ref) {
    const [on, set] = useControllable(checked, defaultChecked, (v) => onCheckedChange?.(v === true));
    return /* @__PURE__ */ (0, import_jsx_runtime13.jsxs)("button", { ref, type: "button", role: "checkbox", "aria-checked": on, className: cx("art-checkbox", className), onClick: () => set(on !== true), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime13.jsx)("span", { className: "art-checkbox__box", children: /* @__PURE__ */ (0, import_jsx_runtime13.jsx)("svg", { viewBox: "0 0 12 12", fill: "none", stroke: "currentColor", strokeWidth: 2, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true", children: on === "mixed" ? /* @__PURE__ */ (0, import_jsx_runtime13.jsx)("path", { d: "M2.5 6h7" }) : /* @__PURE__ */ (0, import_jsx_runtime13.jsx)("path", { d: "M2.5 6.2 5 8.6 9.6 3.6" }) }) }),
      (children || hint) && /* @__PURE__ */ (0, import_jsx_runtime13.jsxs)("span", { className: "art-checkbox__text", children: [
        children,
        hint && /* @__PURE__ */ (0, import_jsx_runtime13.jsx)("span", { className: "art-checkbox__hint", children: hint })
      ] })
    ] });
  });
  function Display({ as: Tag2 = "h2", size = "lg", className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)(Tag2, { className: cx("art-display", `art-display--${size}`, className), ...rest, children });
  }
  function Accent({ children }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)("span", { className: "art-accent-text", children });
  }
  function Text({ as: Tag2 = "p", size = "sm", tone = 1, weight = "regular", className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)(
      Tag2,
      {
        className: cx("art-text", `art-text--${size}`, tone !== 1 && `art-text--${tone}`, weight !== "regular" && `art-text--${weight}`, className),
        ...rest,
        children
      }
    );
  }
  function MonoLabel({ className, children, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)("span", { className: cx("art-mono-label", className), ...rest, children });
  }
  function Skeleton({ width = "100%", height = 16, radius, circle, className, style, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)(
      "div",
      {
        "aria-hidden": "true",
        className: cx("art-skeleton", className),
        style: { width, height, borderRadius: circle ? "50%" : radius, ...style },
        ...rest
      }
    );
  }
  function Spinner({ className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime14.jsx)("span", { role: "status", "aria-label": "\u0417\u0430\u0433\u0440\u0443\u0437\u043A\u0430", className: cx("art-spinner", className), ...rest });
  }
  var motion = {
    duration: { instant: 0, d80: 80, d100: 100, d150: 150, d180: 180, d200: 200, d260: 260, d350: 350, d400: 400, d500: 500 },
    ease: {
      core: "cubic-bezier(0.2, 0.8, 0.2, 1)",
      emphasized: "cubic-bezier(0.32, 0.72, 0, 1)",
      out: "cubic-bezier(0, 0, 0.2, 1)",
      in: "cubic-bezier(0.4, 0, 1, 1)",
      inOut: "cubic-bezier(0.4, 0, 0.2, 1)",
      outQuart: "cubic-bezier(0.22, 1, 0.36, 1)",
      outExpo: "cubic-bezier(0.16, 1, 0.3, 1)",
      spring: "cubic-bezier(0.34, 1.56, 0.64, 1)",
      swift: "cubic-bezier(0.2, 0, 0, 1)"
    }
  };
  var accents = {
    amber: "#ffc43d",
    ember: "#ff5b24",
    ice: "#52e5f2",
    iris: "#a68cff"
  };
  var defaultAccent = "amber";
  var CLOSE_DELAY = 150;
  function NavBar({
    items,
    current,
    brand,
    end,
    menuWidth = 760,
    overlay = true,
    onNavigate,
    className,
    "aria-label": ariaLabel = "\u0413\u043B\u0430\u0432\u043D\u043E\u0435 \u043C\u0435\u043D\u044E"
  }) {
    const track = useHoverTrack("x");
    const [open, setOpen] = (0, import_react13.useState)(null);
    const [shown, setShown] = (0, import_react13.useState)(null);
    const [fresh, setFresh] = (0, import_react13.useState)(true);
    const [heights, setHeights] = (0, import_react13.useState)({});
    const timer = (0, import_react13.useRef)(0);
    const wrap = (0, import_react13.useRef)(null);
    const layers = (0, import_react13.useRef)(/* @__PURE__ */ new Map());
    const menuKeys = items.filter((i) => i.menu).map((i) => i.value);
    const uid = (0, import_react13.useRef)(`art-nav-${Math.random().toString(36).slice(2, 8)}`).current;
    const cancel = () => window.clearTimeout(timer.current);
    const openMenu = (0, import_react13.useCallback)(
      (v) => {
        cancel();
        setOpen((prev) => {
          if (v && !prev) setFresh(true);
          return v;
        });
        if (v) setShown(v);
      },
      []
    );
    const scheduleClose = () => {
      cancel();
      timer.current = window.setTimeout(() => {
        setOpen(null);
        track.onLeave();
      }, CLOSE_DELAY);
    };
    (0, import_react13.useEffect)(() => {
      if (!fresh || !open) return;
      let b = 0;
      const a = requestAnimationFrame(() => {
        b = requestAnimationFrame(() => setFresh(false));
      });
      return () => {
        cancelAnimationFrame(a);
        cancelAnimationFrame(b);
      };
    }, [fresh, open]);
    (0, import_react13.useLayoutEffect)(() => {
      const ro = new ResizeObserver((entries) => {
        setHeights((h) => {
          const next = { ...h };
          for (const e of entries) {
            const key = e.target.dataset.key;
            next[key] = e.target.offsetHeight;
          }
          return next;
        });
      });
      layers.current.forEach((el) => ro.observe(el));
      return () => ro.disconnect();
    }, [menuKeys.join("|")]);
    (0, import_react13.useEffect)(() => {
      if (!open) return;
      const onKey = (e) => {
        if (e.key === "Escape") {
          setOpen(null);
          track.onLeave();
        }
      };
      window.addEventListener("keydown", onKey);
      return () => window.removeEventListener("keydown", onKey);
    }, [open, track]);
    (0, import_react13.useEffect)(() => () => cancel(), []);
    const activeIdx = shown ? menuKeys.indexOf(shown) : -1;
    const onBlur = (e) => {
      if (!wrap.current?.contains(e.relatedTarget)) {
        setOpen(null);
        track.onLeave();
      }
    };
    return /* @__PURE__ */ (0, import_jsx_runtime15.jsxs)(import_jsx_runtime15.Fragment, { children: [
      /* @__PURE__ */ (0, import_jsx_runtime15.jsxs)("nav", { className: cx("art-navbar", className), "data-open": open ? "true" : "false", "aria-label": ariaLabel, children: [
        brand && /* @__PURE__ */ (0, import_jsx_runtime15.jsx)("div", { className: "art-navbar__brand", children: brand }),
        /* @__PURE__ */ (0, import_jsx_runtime15.jsxs)("div", { ref: wrap, className: "art-navbar__wrap", onMouseLeave: scheduleClose, onMouseEnter: cancel, onBlur, children: [
          /* @__PURE__ */ (0, import_jsx_runtime15.jsxs)("div", { className: "art-navbar__list", children: [
            /* @__PURE__ */ (0, import_jsx_runtime15.jsx)("span", { className: "art-navbar__track", "aria-hidden": "true", ...track.trackProps }),
            items.map((it) => {
              const common = {
                className: "art-navbar__item",
                "aria-current": it.value === current ? "page" : void 0,
                onMouseEnter: (e) => {
                  track.onItemEnter(e);
                  openMenu(it.menu ? it.value : null);
                },
                onFocus: () => openMenu(it.menu ? it.value : null)
              };
              const menuAttrs = it.menu ? { "aria-expanded": open === it.value, "aria-controls": `${uid}-menu`, "aria-haspopup": true } : {};
              if (it.href)
                return /* @__PURE__ */ (0, import_jsx_runtime15.jsx)("a", { href: it.href, ...common, ...menuAttrs, onClick: (e) => onNavigate?.(it.value, e), children: it.label }, it.value);
              return /* @__PURE__ */ (0, import_jsx_runtime15.jsx)(
                "button",
                {
                  type: "button",
                  ...common,
                  ...menuAttrs,
                  onClick: (e) => it.menu ? openMenu(open === it.value ? null : it.value) : onNavigate?.(it.value, e),
                  children: it.label
                },
                it.value
              );
            })
          ] }),
          menuKeys.length > 0 && /* @__PURE__ */ (0, import_jsx_runtime15.jsx)(
            "div",
            {
              id: `${uid}-menu`,
              className: "art-megamenu",
              "data-open": open ? "true" : "false",
              "data-fresh": fresh ? "true" : "false",
              style: { "--menu-w": `${menuWidth}px` },
              children: /* @__PURE__ */ (0, import_jsx_runtime15.jsx)(
                "div",
                {
                  className: "art-megamenu__viewport",
                  style: { "--menu-h": shown && heights[shown] ? `${heights[shown]}px` : "auto" },
                  children: items.filter((i) => i.menu).map((it, idx) => /* @__PURE__ */ (0, import_jsx_runtime15.jsx)(
                    "div",
                    {
                      "data-key": it.value,
                      ref: (el) => {
                        if (el) layers.current.set(it.value, el);
                        else layers.current.delete(it.value);
                      },
                      className: "art-megamenu__layer",
                      "data-pos": idx === activeIdx ? "active" : idx < activeIdx ? "before" : "after",
                      "aria-hidden": idx !== activeIdx,
                      children: it.menu
                    },
                    it.value
                  ))
                }
              )
            }
          )
        ] }),
        end && /* @__PURE__ */ (0, import_jsx_runtime15.jsx)("div", { className: "art-navbar__end", children: end })
      ] }),
      overlay && /* @__PURE__ */ (0, import_jsx_runtime15.jsx)("div", { className: "art-nav-overlay", "data-open": open ? "true" : "false", "aria-hidden": "true" })
    ] });
  }
  function MenuPanel({ children, className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { className: cx("art-menu", className), children });
  }
  function MenuCards({ children, columns = 4 }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { className: "art-menu__cards", style: { "--cols": columns }, children });
  }
  function MenuCard({ media, label, className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("a", { className: cx("art-menu-card", className), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-card__media", children: media }),
      /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-card__label", children: label })
    ] });
  }
  function MenuColumns({ children, columns = 2 }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { className: "art-menu__cols", style: { "--cols": columns }, children });
  }
  function MenuList({ title, children, more, moreLabel = "\u0415\u0449\u0451" }) {
    const [open, setOpen] = (0, import_react14.useState)(false);
    const id = (0, import_react14.useId)();
    const track = useListTrack(".art-menu-item");
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("div", { className: "art-menu-list", ...track.listProps, children: [
      /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-list-track", "aria-hidden": "true", ...track.trackProps }),
      title && /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { className: "art-menu-list__title", children: title }),
      children,
      more && /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)(import_jsx_runtime16.Fragment, { children: [
        /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { id, className: "art-menu-more", "data-open": open ? "true" : "false", children: /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("div", { children: more }) }),
        /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("button", { type: "button", className: "art-menu-item art-menu-more-btn", "aria-expanded": open, "aria-controls": id, onClick: () => setOpen(!open), children: [
          open ? "\u0421\u0432\u0435\u0440\u043D\u0443\u0442\u044C" : moreLabel,
          /* @__PURE__ */ (0, import_jsx_runtime16.jsx)(IconChevronDown, {})
        ] })
      ] })
    ] });
  }
  function MenuItem({ icon, label, description, badge, className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("a", { className: cx("art-menu-item", className), ...rest, children: [
      icon && /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-item__icon", children: icon }),
      /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { children: label }),
      description && /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-item__desc", children: description }),
      badge
    ] });
  }
  function MenuPromo({ icon, title, description, cta = "\u041F\u043E\u043F\u0440\u043E\u0431\u043E\u0432\u0430\u0442\u044C", className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("a", { className: cx("art-menu-promo", className), ...rest, children: [
      icon,
      /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-promo__title", children: title }),
      description && /* @__PURE__ */ (0, import_jsx_runtime16.jsx)("span", { className: "art-menu-promo__desc", children: description }),
      /* @__PURE__ */ (0, import_jsx_runtime16.jsxs)("span", { className: "art-menu-promo__cta", children: [
        cta,
        /* @__PURE__ */ (0, import_jsx_runtime16.jsx)(IconChevronRight, {})
      ] })
    ] });
  }
  function Sidebar({
    head,
    foot,
    collapsed,
    onCollapsedChange,
    toggleLabels = ["\u0421\u0432\u0435\u0440\u043D\u0443\u0442\u044C \u043F\u0430\u043D\u0435\u043B\u044C", "\u0420\u0430\u0437\u0432\u0435\u0440\u043D\u0443\u0442\u044C \u043F\u0430\u043D\u0435\u043B\u044C"],
    children,
    className,
    "aria-label": al = "\u041D\u0430\u0432\u0438\u0433\u0430\u0446\u0438\u044F"
  }) {
    const toggle = onCollapsedChange && /* @__PURE__ */ (0, import_jsx_runtime17.jsx)(
      IconButton,
      {
        className: "art-sidebar__toggle",
        icon: /* @__PURE__ */ (0, import_jsx_runtime17.jsx)(IconSidebar, {}),
        label: collapsed ? toggleLabels[1] : toggleLabels[0],
        "aria-expanded": !collapsed,
        variant: "quiet",
        onClick: () => onCollapsedChange(!collapsed)
      }
    );
    return /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("aside", { className: cx("art-sidebar", className), "data-collapsed": collapsed ? "true" : "false", "aria-label": al, children: [
      (head || toggle) && /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("div", { className: "art-sidebar__head", children: [
        head,
        toggle
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("div", { className: "art-sidebar__body", children }),
      foot && /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("div", { className: "art-sidebar__foot", children: foot })
    ] });
  }
  function WorkspaceSwitcher({ logo, name, className, type, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("button", { type: type ?? "button", className: cx("art-workspace", className), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-workspace__logo", children: logo }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-workspace__name", children: name }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-workspace__chev", "aria-hidden": "true", children: /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("svg", { className: "art-icon", viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round", strokeLinejoin: "round", children: /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("path", { d: "m8 9.5 4-4 4 4M8 14.5l4 4 4-4" }) }) })
    ] });
  }
  function SideGroup({ title, actions, children }) {
    const track = useHoverTrack("y");
    return /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("div", { className: "art-side-group", onMouseLeave: track.onLeave, children: [
      (title || actions) && /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("div", { className: "art-side-group__title", children: [
        /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { children: title }),
        actions
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-side-group__track", "aria-hidden": "true", ...track.trackProps }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("div", { style: { display: "contents" }, onMouseOver: (e) => {
        const item = e.target.closest(".art-side-item");
        if (item && item !== e.relatedTarget?.closest(".art-side-item")) {
          track.onItemEnter({ currentTarget: item });
        }
      }, children })
    ] });
  }
  function SideItem({ icon, tone, label, end, active, className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime17.jsxs)("a", { className: cx("art-side-item", className), "aria-current": active ? "page" : void 0, ...rest, children: [
      icon && /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-side-item__icon", style: tone ? { "--tone": tone } : void 0, children: icon }),
      /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-side-item__label", children: label }),
      end && /* @__PURE__ */ (0, import_jsx_runtime17.jsx)("span", { className: "art-side-item__end", children: end })
    ] });
  }
  function Composer({
    value,
    defaultValue = "",
    onValueChange,
    header,
    shelf,
    assist,
    tools,
    action,
    progress,
    onFiles,
    dropLabel = "\u041E\u0442\u043F\u0443\u0441\u0442\u0438, \u0447\u0442\u043E\u0431\u044B \u0434\u043E\u0431\u0430\u0432\u0438\u0442\u044C \u0440\u0435\u0444\u0435\u0440\u0435\u043D\u0441",
    hint = true,
    maxHeight = 220,
    onSubmit,
    className,
    placeholder = "\u041E\u043F\u0438\u0448\u0438, \u0447\u0442\u043E \u0445\u043E\u0447\u0435\u0448\u044C \u0443\u0432\u0438\u0434\u0435\u0442\u044C",
    ...rest
  }) {
    const [v, set] = useControllable(value, defaultValue, onValueChange);
    const ta = (0, import_react15.useRef)(null);
    const [drop, setDrop] = (0, import_react15.useState)(false);
    const depth = (0, import_react15.useRef)(0);
    (0, import_react15.useLayoutEffect)(() => {
      const el = ta.current;
      if (!el) return;
      const prev = el.style.height;
      el.style.height = "auto";
      const next = Math.min(el.scrollHeight, maxHeight);
      el.style.height = prev || `${next}px`;
      requestAnimationFrame(() => {
        el.style.height = `${next}px`;
      });
    }, [v, maxHeight]);
    const dnd = onFiles ? {
      onDragEnter: (e) => {
        if (!e.dataTransfer.types.includes("Files")) return;
        depth.current += 1;
        setDrop(true);
      },
      onDragLeave: () => {
        depth.current = Math.max(0, depth.current - 1);
        if (!depth.current) setDrop(false);
      },
      onDragOver: (e) => {
        if (e.dataTransfer.types.includes("Files")) e.preventDefault();
      },
      onDrop: (e) => {
        e.preventDefault();
        depth.current = 0;
        setDrop(false);
        const files = Array.from(e.dataTransfer.files);
        if (files.length) onFiles(files);
      }
    } : {};
    const running = progress !== void 0 && progress !== false;
    const hasShelf = Array.isArray(shelf) ? shelf.some(Boolean) : Boolean(shelf);
    const surface = /* @__PURE__ */ (0, import_jsx_runtime18.jsxs)("div", { className: cx("art-composer", !header && className), "data-running": running || void 0, "data-drop": drop || void 0, ...dnd, children: [
      /* @__PURE__ */ (0, import_jsx_runtime18.jsx)(
        "div",
        {
          className: "art-composer__progress",
          "data-indeterminate": progress === true || void 0,
          role: running ? "progressbar" : void 0,
          "aria-valuenow": typeof progress === "number" ? Math.round(progress * 100) : void 0,
          style: typeof progress === "number" ? { "--p": `${progress * 100}%` } : void 0,
          children: /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("span", {})
        }
      ),
      hasShelf && /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("div", { className: "art-composer__shelf", children: shelf }),
      /* @__PURE__ */ (0, import_jsx_runtime18.jsxs)("div", { className: "art-composer__field", children: [
        /* @__PURE__ */ (0, import_jsx_runtime18.jsx)(
          "textarea",
          {
            ref: ta,
            rows: 2,
            className: "art-composer__input",
            value: v,
            placeholder,
            onChange: (e) => set(e.target.value),
            onKeyDown: (e) => {
              if (onSubmit && e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
                e.preventDefault();
                onSubmit();
              }
            },
            ...rest
          }
        ),
        assist && /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("div", { className: "art-composer__assist", children: assist })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime18.jsxs)("div", { className: "art-composer__bar", children: [
        tools,
        /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("span", { className: "art-composer__spacer" }),
        hint && onSubmit && /* @__PURE__ */ (0, import_jsx_runtime18.jsxs)("span", { className: "art-composer__hint", "aria-hidden": "true", children: [
          /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("kbd", { children: "\u2318" }),
          /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("kbd", { children: "\u21B5" })
        ] }),
        action
      ] }),
      onFiles && /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("div", { className: "art-composer__drop", "aria-hidden": "true", children: dropLabel })
    ] });
    if (!header) return surface;
    return /* @__PURE__ */ (0, import_jsx_runtime18.jsxs)("div", { className: cx("art-composer-stack", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime18.jsx)("div", { className: "art-composer__header", children: header }),
      surface
    ] });
  }
  var ParamCard = (0, import_react16.forwardRef)(function ParamCard2({ thumb, label, value, selected, className, type, ...rest }, ref) {
    return /* @__PURE__ */ (0, import_jsx_runtime19.jsxs)("button", { ref, type: type ?? "button", "aria-pressed": selected === void 0 ? void 0 : selected, className: cx("art-param", className), ...rest, children: [
      thumb && /* @__PURE__ */ (0, import_jsx_runtime19.jsx)("span", { className: "art-param__thumb", children: thumb }),
      /* @__PURE__ */ (0, import_jsx_runtime19.jsxs)("span", { className: "art-param__text", children: [
        /* @__PURE__ */ (0, import_jsx_runtime19.jsx)(MonoLabel, { children: label }),
        /* @__PURE__ */ (0, import_jsx_runtime19.jsx)("span", { className: "art-param__value", children: value })
      ] })
    ] });
  });
  function ModeSwitch({ items, value, defaultValue, onValueChange, className, "aria-label": al = "\u0420\u0435\u0436\u0438\u043C" }) {
    const [cur, set] = useControllable(value, defaultValue ?? items[0]?.value ?? "", onValueChange);
    const refs = (0, import_react17.useRef)(/* @__PURE__ */ new Map());
    const [pos, setPos] = (0, import_react17.useState)({ y: 0, h: 0, ready: false });
    (0, import_react17.useLayoutEffect)(() => {
      const el = refs.current.get(cur);
      if (!el) return;
      setPos((p) => ({ y: el.offsetTop, h: el.offsetHeight, ready: p.h > 0 }));
    }, [cur]);
    (0, import_react17.useLayoutEffect)(() => {
      if (pos.h > 0 && !pos.ready) {
        const id = requestAnimationFrame(() => setPos((p) => ({ ...p, ready: true })));
        return () => cancelAnimationFrame(id);
      }
    }, [pos.h, pos.ready]);
    const onKey = (e) => {
      const i = items.findIndex((x) => x.value === cur);
      const d = e.key === "ArrowDown" || e.key === "ArrowRight" ? 1 : e.key === "ArrowUp" || e.key === "ArrowLeft" ? -1 : 0;
      if (!d) return;
      e.preventDefault();
      const next = items[(i + d + items.length) % items.length].value;
      set(next);
      refs.current.get(next)?.focus();
    };
    return /* @__PURE__ */ (0, import_jsx_runtime20.jsxs)("div", { role: "radiogroup", "aria-label": al, className: cx("art-mode", className), onKeyDown: onKey, children: [
      /* @__PURE__ */ (0, import_jsx_runtime20.jsx)(
        "span",
        {
          className: "art-mode__indicator",
          "aria-hidden": "true",
          "data-instant": pos.ready ? "false" : "true",
          style: { "--y": `${pos.y}px`, "--h": `${pos.h}px` }
        }
      ),
      items.map((it) => /* @__PURE__ */ (0, import_jsx_runtime20.jsxs)(
        "button",
        {
          ref: (el) => {
            if (el) refs.current.set(it.value, el);
            else refs.current.delete(it.value);
          },
          type: "button",
          role: "radio",
          "aria-checked": it.value === cur,
          tabIndex: it.value === cur ? 0 : -1,
          className: "art-mode__btn",
          onClick: () => set(it.value),
          children: [
            it.icon,
            it.label
          ]
        },
        it.value
      ))
    ] });
  }
  function Notice({ icon, title, description, action, onClose, className }) {
    const [leaving, setLeaving] = (0, import_react18.useState)(false);
    const [gone, setGone] = (0, import_react18.useState)(false);
    if (gone) return null;
    return /* @__PURE__ */ (0, import_jsx_runtime21.jsxs)(
      "div",
      {
        role: "status",
        className: cx("art-notice", className),
        "data-leaving": leaving ? "true" : "false",
        onTransitionEnd: (e) => {
          if (leaving && e.propertyName === "opacity") {
            setGone(true);
            onClose?.();
          }
        },
        children: [
          icon && /* @__PURE__ */ (0, import_jsx_runtime21.jsx)("span", { className: "art-notice__icon", children: icon }),
          /* @__PURE__ */ (0, import_jsx_runtime21.jsxs)("span", { className: "art-notice__text", children: [
            /* @__PURE__ */ (0, import_jsx_runtime21.jsx)("span", { className: "art-notice__title", children: title }),
            description && /* @__PURE__ */ (0, import_jsx_runtime21.jsx)("span", { className: "art-notice__desc", children: description })
          ] }),
          action,
          onClose && /* @__PURE__ */ (0, import_jsx_runtime21.jsx)("button", { type: "button", className: "art-btn art-btn--ghost art-btn--md art-icon-btn art-btn--round", "aria-label": "\u0417\u0430\u043A\u0440\u044B\u0442\u044C", onClick: () => setLeaving(true), children: /* @__PURE__ */ (0, import_jsx_runtime21.jsx)(IconClose, {}) })
        ]
      }
    );
  }
  function MediaCard({
    media,
    ratio = "16 / 9",
    variant = "tile",
    title,
    subtitle,
    badge,
    chip,
    chipMore,
    actions,
    className,
    onMouseEnter,
    onMouseLeave,
    ...rest
  }) {
    const root = (0, import_react19.useRef)(null);
    const video = () => root.current?.querySelector("video") ?? null;
    return /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)(
      "a",
      {
        ref: root,
        className: cx("art-card", `art-card--${variant}`, actions ? "art-card--has-actions" : void 0, className),
        onMouseEnter: (e) => {
          video()?.play().catch(() => {
          });
          onMouseEnter?.(e);
        },
        onMouseLeave: (e) => {
          video()?.pause();
          onMouseLeave?.(e);
        },
        ...rest,
        children: [
          /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-card__media", style: { "--ratio": ratio }, children: [
            media,
            /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__sheen", "aria-hidden": "true" }),
            /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__shade", "aria-hidden": "true" }),
            badge && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__badge", children: badge }),
            actions && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__actions", onClick: (e) => e.preventDefault(), children: actions }),
            chip && /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-card__chip", children: [
              /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__chip-main", children: chip }),
              chipMore && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__reveal", children: /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { children: /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { children: chipMore }) }) })
            ] }),
            variant === "overlay" && (title || subtitle) && /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-card__over", children: [
              title && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__title", children: title }),
              subtitle && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__sub", children: subtitle })
            ] })
          ] }),
          variant === "tile" && (title || subtitle) && /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-card__body", children: [
            title && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__title", children: title }),
            subtitle && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-card__sub", children: subtitle })
          ] })
        ]
      }
    );
  }
  function FeatureTile({ icon, badge, title, description, className, ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("a", { className: cx("art-tile", className), ...rest, children: [
      /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-tile__top", children: [
        /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-tile__icon", children: icon }),
        badge
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("span", { className: "art-tile__title", children: [
        title,
        /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-tile__arrow", children: /* @__PURE__ */ (0, import_jsx_runtime22.jsx)(IconArrowRight, {}) })
      ] }),
      description && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-tile__desc", children: description })
    ] });
  }
  function AppCard({ media, badge, title, description, action, className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("div", { className: cx("art-app", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("div", { className: "art-app__media", children: [
        media,
        badge && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("span", { className: "art-app__badge", children: badge })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("div", { className: "art-app__body", children: [
        /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("div", { className: "art-app__title", children: title }),
        description && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("div", { className: "art-app__desc", children: description }),
        action && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("div", { className: "art-app__cta", children: action })
      ] })
    ] });
  }
  function SectionHeader({ title, subtitle, href, linkLabel = "\u0421\u043C\u043E\u0442\u0440\u0435\u0442\u044C \u0432\u0441\u0435", className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("div", { className: cx("art-section-head", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("div", { className: "art-section-head__text", children: [
        /* @__PURE__ */ (0, import_jsx_runtime22.jsx)(Display, { as: "h2", size: "sm", children: title }),
        subtitle && /* @__PURE__ */ (0, import_jsx_runtime22.jsx)("div", { className: "art-section-head__sub", children: subtitle })
      ] }),
      href && /* @__PURE__ */ (0, import_jsx_runtime22.jsxs)("a", { className: "art-see-all", href, children: [
        linkLabel,
        /* @__PURE__ */ (0, import_jsx_runtime22.jsx)(IconChevronRight, {})
      ] })
    ] });
  }
  function Masonry({ children, columns = 4, minWidth = 220, gap = 12, reveal, className }) {
    const items = import_react19.Children.toArray(children).map(
      (c, i) => reveal && (0, import_react19.isValidElement)(c) ? (0, import_react19.cloneElement)(c, {
        style: { ...c.props.style ?? {}, "--i": i }
      }) : c
    );
    return /* @__PURE__ */ (0, import_jsx_runtime22.jsx)(
      "div",
      {
        className: cx("art-masonry", reveal && "art-masonry--reveal", className),
        style: { "--cols": columns, "--min": `${minWidth}px`, "--gap": `${gap}px` },
        children: items
      }
    );
  }
  function Popover({ trigger, open, defaultOpen = false, onOpenChange, side = "top", align = "start", width = 320, title, className, children }) {
    const [isOpen, setOpen] = useControllable(open, defaultOpen, onOpenChange);
    const root = (0, import_react20.useRef)(null);
    const pop = (0, import_react20.useRef)(null);
    const id = (0, import_react20.useId)();
    const [place, setPlace] = (0, import_react20.useState)({ side, align });
    (0, import_react20.useLayoutEffect)(() => {
      if (!isOpen || !root.current || !pop.current) return;
      const a = root.current.getBoundingClientRect();
      const h = pop.current.offsetHeight + 8;
      const w = pop.current.offsetWidth;
      const vh = window.innerHeight;
      const vw = document.documentElement.clientWidth;
      let sd = side;
      if (sd === "top" && a.top - h < 8 && vh - a.bottom > a.top) sd = "bottom";
      else if (sd === "bottom" && a.bottom + h > vh - 8 && a.top > vh - a.bottom) sd = "top";
      let al = align;
      if (al === "start" && a.left + w > vw - 8) al = "end";
      else if (al === "end" && a.right - w < 8) al = "start";
      setPlace({ side: sd, align: al });
    }, [isOpen, side, align]);
    (0, import_react20.useEffect)(() => {
      if (!isOpen) return;
      const down = (e) => {
        if (root.current && !root.current.contains(e.target)) setOpen(false);
      };
      const key = (e) => {
        if (e.key === "Escape") {
          setOpen(false);
          root.current?.firstElementChild?.focus();
        }
      };
      document.addEventListener("pointerdown", down);
      document.addEventListener("keydown", key);
      return () => {
        document.removeEventListener("pointerdown", down);
        document.removeEventListener("keydown", key);
      };
    }, [isOpen, setOpen]);
    return /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("span", { ref: root, className: "art-popover-anchor", children: [
      (0, import_react20.cloneElement)(trigger, {
        onClick: (e) => {
          trigger.props.onClick?.(e);
          setOpen(!isOpen);
        },
        "aria-expanded": isOpen,
        "aria-controls": id
      }),
      /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)(
        "div",
        {
          id,
          role: "dialog",
          "aria-label": typeof title === "string" ? title : void 0,
          className: cx("art-popover", className),
          "data-open": isOpen,
          ref: pop,
          "data-side": place.side,
          "data-align": place.align,
          style: { "--pop-w": `${width}px` },
          children: [
            title && /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("div", { className: "art-popover__title", children: title }),
            children
          ]
        }
      )
    ] });
  }
  function Option({ label, end, row, className, children }) {
    return /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("div", { className: cx("art-option", row && "art-option--row", className), children: [
      (label || end) && /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("div", { className: "art-option__head", children: [
        /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { children: label }),
        !row && end
      ] }),
      children,
      row && end
    ] });
  }
  function PickList({ items, value, defaultValue, onValueChange, "aria-label": al, searchable, searchPlaceholder = "\u041D\u0430\u0439\u0442\u0438", emptyLabel = "\u041D\u0438\u0447\u0435\u0433\u043E \u043D\u0435 \u043D\u0430\u0448\u043B\u043E\u0441\u044C" }) {
    const [cur, set] = useControllable(value, defaultValue ?? items[0]?.value ?? "", onValueChange);
    const [q, setQ] = (0, import_react20.useState)("");
    const track = useListTrack(".art-pick__item");
    const query = q.trim().toLowerCase();
    const shown = query ? items.filter((it) => `${typeof it.label === "string" ? it.label : ""} ${it.keywords ?? ""} ${it.value}`.toLowerCase().includes(query)) : items;
    return /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("div", { className: "art-pick-wrap", children: [
      searchable && /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("label", { className: "art-pick__search", children: [
        /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("svg", { viewBox: "0 0 24 24", width: "16", height: "16", fill: "none", stroke: "currentColor", strokeWidth: "1.75", strokeLinecap: "round", "aria-hidden": "true", children: [
          /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("circle", { cx: "11", cy: "11", r: "6.5" }),
          /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("path", { d: "m20 20-4.2-4.2" })
        ] }),
        /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("input", { value: q, onChange: (e) => setQ(e.target.value), placeholder: searchPlaceholder, "aria-label": searchPlaceholder })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("div", { className: "art-pick", role: "radiogroup", "aria-label": al, ...track.listProps, children: [
        /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { className: "art-list-track", "aria-hidden": "true", ...track.trackProps }),
        !shown.length && /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("div", { className: "art-pick__empty", children: emptyLabel }),
        shown.map((it) => /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("button", { type: "button", role: "radio", "aria-checked": cur === it.value, className: "art-pick__item", onClick: () => set(it.value), children: [
          it.icon && /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { className: "art-pick__icon", children: it.icon }),
          /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("span", { className: "art-pick__text", children: [
            /* @__PURE__ */ (0, import_jsx_runtime23.jsxs)("span", { className: "art-pick__label", children: [
              it.label,
              it.badge
            ] }),
            it.description && /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { className: "art-pick__desc", children: it.description }),
            it.meta && /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { className: "art-pick__meta", children: it.meta.map((m, i) => /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("span", { children: m }, i)) })
          ] }),
          /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("svg", { className: "art-pick__check", viewBox: "0 0 24 24", width: "16", height: "16", fill: "none", stroke: "currentColor", strokeWidth: "2", strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true", children: /* @__PURE__ */ (0, import_jsx_runtime23.jsx)("path", { d: "m5 12.5 4.5 4.5L19 7.5" }) })
        ] }, it.value))
      ] })
    ] });
  }
  var BOX = 22;
  function RatioPicker({ options = ["9:16", "3:4", "1:1", "4:3", "16:9"], value, defaultValue, onValueChange, "aria-label": al = "\u0424\u043E\u0440\u043C\u0430\u0442 \u043A\u0430\u0434\u0440\u0430" }) {
    const [cur, set] = useControllable(value, defaultValue ?? options[0], onValueChange);
    const onKey = (e) => {
      const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
      if (!d) return;
      e.preventDefault();
      const i = options.indexOf(cur);
      set(options[(i + d + options.length) % options.length]);
    };
    return /* @__PURE__ */ (0, import_jsx_runtime24.jsx)("div", { className: "art-ratio", role: "radiogroup", "aria-label": al, onKeyDown: onKey, style: { "--n": options.length }, children: options.map((o) => {
      const [w, h] = o.split(":").map(Number);
      const k = BOX / Math.max(w, h);
      return /* @__PURE__ */ (0, import_jsx_runtime24.jsxs)("button", { type: "button", role: "radio", "aria-checked": cur === o, tabIndex: cur === o ? 0 : -1, className: "art-ratio__btn", onClick: () => set(o), children: [
        /* @__PURE__ */ (0, import_jsx_runtime24.jsx)("span", { className: "art-ratio__shape", style: { "--rw": Math.round(w * k), "--rh": Math.round(h * k) } }),
        o
      ] }, o);
    }) });
  }
  function Tag({ label, children, onRemove, removeLabel = "\u0423\u0431\u0440\u0430\u0442\u044C", className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime25.jsxs)("span", { className: cx("art-tag", !onRemove && "art-tag--static", className), children: [
      label && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-tag__label", children: label }),
      children,
      onRemove && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("button", { type: "button", className: "art-tag__x", "aria-label": removeLabel, onClick: onRemove, children: /* @__PURE__ */ (0, import_jsx_runtime25.jsx)(IconClose, {}) })
    ] });
  }
  function Attachment({ media, label, onRemove, removeLabel = "\u0423\u0431\u0440\u0430\u0442\u044C \u0444\u0430\u0439\u043B", className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime25.jsxs)("span", { className: cx("art-attach", className), children: [
      media,
      label && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-attach__label", children: label }),
      onRemove && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("button", { type: "button", className: "art-attach__x", "aria-label": removeLabel, onClick: onRemove, children: /* @__PURE__ */ (0, import_jsx_runtime25.jsx)(IconClose, {}) })
    ] });
  }
  function AttachmentAdd({ onFiles, accept = "image/*", multiple = true, label = "\u0420\u0435\u0444\u0435\u0440\u0435\u043D\u0441", count, wide, hint, icons, className }) {
    const input = (0, import_react21.useRef)(null);
    const [over, setOver] = (0, import_react21.useState)(false);
    const drop = (e) => {
      e.preventDefault();
      e.stopPropagation();
      setOver(false);
      const f = Array.from(e.dataTransfer.files);
      if (f.length) onFiles(f);
    };
    return /* @__PURE__ */ (0, import_jsx_runtime25.jsxs)(
      "button",
      {
        type: "button",
        className: cx("art-attach-add", wide && "art-attach-add--wide", className),
        "data-over": over || void 0,
        onClick: () => input.current?.click(),
        onDragOver: (e) => {
          if (e.dataTransfer.types.includes("Files")) {
            e.preventDefault();
            setOver(true);
          }
        },
        onDragLeave: () => setOver(false),
        onDrop: drop,
        children: [
          wide && icons?.length ? /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-attach-add__stack", children: icons.map((ic, i) => /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { children: ic }, i)) }) : /* @__PURE__ */ (0, import_jsx_runtime25.jsx)(IconPlus, {}),
          /* @__PURE__ */ (0, import_jsx_runtime25.jsxs)("span", { className: "art-attach-add__text", children: [
            /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-attach-add__label", children: label }),
            wide && hint && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-attach-add__hint", children: hint })
          ] }),
          count && /* @__PURE__ */ (0, import_jsx_runtime25.jsx)("span", { className: "art-attach-add__count", children: count }),
          /* @__PURE__ */ (0, import_jsx_runtime25.jsx)(
            "input",
            {
              ref: input,
              type: "file",
              hidden: true,
              accept,
              multiple,
              onChange: (e) => {
                const f = Array.from(e.target.files ?? []);
                if (f.length) onFiles(f);
                e.target.value = "";
              }
            }
          )
        ]
      }
    );
  }
  function SendButton({ label = "\u0421\u043E\u0437\u0434\u0430\u0442\u044C", cost, running, stopLabel = "\u0421\u0442\u043E\u043F", className, type = "button", ...rest }) {
    return /* @__PURE__ */ (0, import_jsx_runtime26.jsx)("button", { type, className: cx("art-send", className), "data-running": running || void 0, ...rest, children: running ? /* @__PURE__ */ (0, import_jsx_runtime26.jsxs)(import_jsx_runtime26.Fragment, { children: [
      /* @__PURE__ */ (0, import_jsx_runtime26.jsx)(IconStop, {}),
      " ",
      stopLabel
    ] }) : /* @__PURE__ */ (0, import_jsx_runtime26.jsxs)(import_jsx_runtime26.Fragment, { children: [
      label,
      cost !== void 0 && /* @__PURE__ */ (0, import_jsx_runtime26.jsxs)("span", { className: "art-send__cost", children: [
        /* @__PURE__ */ (0, import_jsx_runtime26.jsx)(IconSpark, {}),
        cost
      ] })
    ] }) });
  }
  var shared = null;
  function getAudioContext() {
    if (!shared || shared.state === "closed") shared = new AudioContext();
    return shared;
  }
  var mediaNodes = /* @__PURE__ */ new WeakMap();
  function connectAnalyser(source, fftSize = 256, smoothing = 0.78) {
    const ctx = source instanceof AudioNode ? source.context : getAudioContext();
    const analyser = ctx.createAnalyser();
    analyser.fftSize = fftSize;
    analyser.smoothingTimeConstant = smoothing;
    let detach;
    if (source instanceof MediaStream) {
      const node = ctx.createMediaStreamSource(source);
      node.connect(analyser);
      detach = () => node.disconnect();
    } else if (source instanceof HTMLMediaElement) {
      let node = mediaNodes.get(source);
      if (!node) {
        node = ctx.createMediaElementSource(source);
        node.connect(ctx.destination);
        mediaNodes.set(source, node);
      }
      const n = node;
      n.connect(analyser);
      detach = () => n.disconnect(analyser);
    } else {
      source.connect(analyser);
      detach = () => source.disconnect(analyser);
    }
    if (ctx.state === "suspended") ctx.resume().catch(() => {
    });
    return {
      ctx,
      analyser,
      dispose: () => {
        try {
          detach();
          analyser.disconnect();
        } catch {
        }
      }
    };
  }
  function useAudioFrame(source, onFrame, fftSize = 256, smoothing = 0.78) {
    const cb = (0, import_react23.useRef)(onFrame);
    cb.current = onFrame;
    (0, import_react23.useEffect)(() => {
      if (!source) {
        cb.current(null);
        return;
      }
      let g;
      try {
        g = connectAnalyser(source, fftSize, smoothing);
      } catch {
        cb.current(null);
        return;
      }
      const freq = new Uint8Array(g.analyser.frequencyBinCount);
      const time = new Uint8Array(g.analyser.fftSize);
      let raf = 0;
      const tick = () => {
        g.analyser.getByteFrequencyData(freq);
        g.analyser.getByteTimeDomainData(time);
        let sum = 0;
        for (let i = 0; i < time.length; i++) {
          const x = (time[i] - 128) / 128;
          sum += x * x;
        }
        cb.current({ freq, time, level: Math.min(1, Math.sqrt(sum / time.length) * 3.2) });
        raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
      return () => {
        cancelAnimationFrame(raf);
        g.dispose();
        cb.current(null);
      };
    }, [source, fftSize, smoothing]);
  }
  var AutoGain = class {
    constructor(floor = 0.3, decay = 0.994) {
      this.floor = floor;
      this.decay = decay;
      this.peak = 0;
    }
    push(frameMax) {
      this.peak = Math.max(this.floor, frameMax, this.peak * this.decay);
      return this.peak;
    }
  };
  function toBands(freq, n, out = new Float32Array(n), reach = 0.45, gain) {
    const max = Math.max(n + 1, Math.floor(freq.length * reach));
    for (let i = 0; i < n; i++) {
      const a = Math.floor(Math.pow(max, i / n));
      const b = Math.max(a + 1, Math.floor(Math.pow(max, (i + 1) / n)));
      let s = 0;
      for (let k = a; k < b; k++) s += freq[k];
      out[i] = s / (b - a) / 255;
    }
    let top = 0;
    for (let i = 0; i < n; i++) top = Math.max(top, out[i]);
    const peak = gain ? gain.push(top) : 1;
    for (let i = 0; i < n; i++) out[i] = Math.min(1, Math.pow(out[i] / peak, 2.2) * 0.95);
    return out;
  }
  function formatTime(sec) {
    if (!isFinite(sec) || sec < 0) sec = 0;
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    return `${m}:${s.toString().padStart(2, "0")}`;
  }
  function AudioBars({ source, bars = 32, variant = "mirror", height = 56, barWidth = 4, gap = 3, color, className, style, "aria-label": al = "\u0423\u0440\u043E\u0432\u0435\u043D\u044C \u0437\u0432\u0443\u043A\u0430" }) {
    const root = (0, import_react22.useRef)(null);
    const vals = (0, import_react22.useRef)(new Float32Array(bars));
    const tmp = (0, import_react22.useRef)(new Float32Array(bars));
    const gain = (0, import_react22.useRef)(new AutoGain());
    (0, import_react22.useEffect)(() => {
      vals.current = new Float32Array(bars);
      tmp.current = new Float32Array(bars);
    }, [bars]);
    useAudioFrame(source, (f) => {
      const el = root.current;
      if (!el) return;
      el.dataset.live = f ? "true" : "false";
      if (!f) return;
      const b = toBands(f.freq, bars, tmp.current, 0.45, gain.current);
      const kids = el.children;
      for (let i = 0; i < bars; i++) {
        const src = variant === "mirror" ? b[Math.min(bars - 1, Math.abs(i - (bars - 1) / 2) * 2) | 0] : b[i];
        const prev = vals.current[i];
        const v = src > prev ? prev + (src - prev) * 0.6 : prev + (src - prev) * 0.18;
        vals.current[i] = v;
        kids[i]?.style.setProperty("--v", v.toFixed(3));
      }
    });
    return /* @__PURE__ */ (0, import_jsx_runtime27.jsx)(
      "div",
      {
        ref: root,
        role: "img",
        "aria-label": al,
        className: cx("art-bars", `art-bars--${variant}`, className),
        "data-live": "false",
        style: { "--h": `${height}px`, "--bw": `${barWidth}px`, "--gap": `${gap}px`, ...color ? { "--c": color } : null, ...style },
        children: Array.from({ length: bars }, (_, i) => /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { style: { "--i": i, "--n": bars } }, i))
      }
    );
  }
  function MicLevel({ source, size = "sm", className, style, "aria-label": al = "\u0413\u0440\u043E\u043C\u043A\u043E\u0441\u0442\u044C \u043C\u0438\u043A\u0440\u043E\u0444\u043E\u043D\u0430" }) {
    const root = (0, import_react22.useRef)(null);
    const lvl = (0, import_react22.useRef)(0);
    const lg = (0, import_react22.useRef)(new AutoGain(0.15));
    useAudioFrame(source, (f) => {
      const el = root.current;
      if (!el) return;
      el.dataset.live = f ? "true" : "false";
      if (!f) return;
      const l = Math.min(1, f.level / lg.current.push(f.level));
      lvl.current = l > lvl.current ? l : lvl.current * 0.88 + l * 0.12;
      el.style.setProperty("--l", lvl.current.toFixed(3));
    });
    return /* @__PURE__ */ (0, import_jsx_runtime27.jsxs)("span", { ref: root, role: "img", "aria-label": al, className: cx("art-miclevel", `art-miclevel--${size}`, className), "data-live": "false", style, children: [
      /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { style: { "--k": 0.55 } }),
      /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { style: { "--k": 1 } }),
      /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { style: { "--k": 0.8 } }),
      /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { style: { "--k": 0.45 } })
    ] });
  }
  function AudioWave({ source, height = 96, layers = 3, color, className, style, "aria-label": al = "\u0412\u043E\u043B\u043D\u0430 \u0437\u0432\u0443\u043A\u0430" }) {
    const cv = (0, import_react22.useRef)(null);
    const state = (0, import_react22.useRef)({ amps: new Float32Array(5), tmp: new Float32Array(5), t: 0, color: "#fff", frame: 0, level: 0, gain: new AutoGain(), lg: new AutoGain(0.15) });
    const draw = (bands, level) => {
      const c = cv.current;
      if (!c) return;
      const g = c.getContext("2d");
      if (!g) return;
      const s = state.current;
      const dpr = window.devicePixelRatio || 1;
      const w = c.clientWidth;
      const h = c.clientHeight;
      if (c.width !== Math.round(w * dpr) || c.height !== Math.round(h * dpr)) {
        c.width = Math.round(w * dpr);
        c.height = Math.round(h * dpr);
      }
      if (s.frame++ % 30 === 0) s.color = color || getComputedStyle(c).getPropertyValue("--art-accent").trim() || "#ffc43d";
      s.level += (level - s.level) * (level > s.level ? 0.3 : 0.06);
      s.t += 0.016 * (1 + s.level * 3);
      for (let k = 0; k < s.amps.length; k++) {
        const target = bands ? bands[k] : 0.06 + 0.03 * Math.sin(s.t * 0.7 + k);
        s.amps[k] += (target - s.amps[k]) * (target > s.amps[k] ? 0.25 : 0.06);
      }
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.clearRect(0, 0, w, h);
      const mid = h / 2;
      const N = Math.max(48, Math.round(w / 6));
      let sum = 0;
      for (let k = 0; k < s.amps.length; k++) sum += s.amps[k];
      const norm = 1 / Math.max(1, sum * 0.75);
      const pad = 4;
      const freqs = [1.2, 2.1, 3.3, 4.6, 6.2];
      const speeds = [1.1, -1.7, 2.3, -2.9, 3.6];
      for (let L = layers - 1; L >= 0; L--) {
        g.beginPath();
        for (let i = 0; i <= N; i++) {
          const x = i / N;
          const taper = Math.pow(Math.sin(Math.PI * x), 1.6);
          let y = 0;
          for (let k = 0; k < s.amps.length; k++) y += s.amps[k] * Math.sin(x * Math.PI * 2 * freqs[k] + s.t * speeds[k] + L * 1.3);
          const py = mid + y * norm * taper * (h / 2 - pad) * (1 - L * 0.28);
          if (i === 0) g.moveTo(0, py);
          else g.lineTo(x * w, py);
        }
        g.lineWidth = L === 0 ? 2.25 : 1.5;
        g.strokeStyle = s.color;
        g.globalAlpha = L === 0 ? 1 : 0.4 / L;
        g.shadowColor = s.color;
        g.shadowBlur = L === 0 ? 6 + s.level * 22 : 0;
        g.stroke();
      }
      g.globalAlpha = 1;
    };
    useAudioFrame(source, (f) => {
      if (f) draw(toBands(f.freq, 5, state.current.tmp, 0.4, state.current.gain), Math.min(1, f.level / state.current.lg.push(f.level)));
    });
    (0, import_react22.useEffect)(() => {
      if (source) return;
      const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      let raf = 0;
      const loop = () => {
        draw(null, 0);
        if (!reduce) raf = requestAnimationFrame(loop);
      };
      loop();
      return () => cancelAnimationFrame(raf);
    }, [source, layers, color]);
    return /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("canvas", { ref: cv, role: "img", "aria-label": al, className: cx("art-wave", className), style: { height, ...style } });
  }
  function AudioOrb({ source, size = 160, className, style, "aria-label": al = "\u0413\u043E\u043B\u043E\u0441" }) {
    const root = (0, import_react22.useRef)(null);
    const sm = (0, import_react22.useRef)({ l: 0, a: 0, b: 0, c: 0 });
    const bands = (0, import_react22.useRef)(new Float32Array(3));
    const gain = (0, import_react22.useRef)(new AutoGain());
    const lg = (0, import_react22.useRef)(new AutoGain(0.15));
    useAudioFrame(source, (f) => {
      const el = root.current;
      if (!el) return;
      el.dataset.live = f ? "true" : "false";
      if (!f) return;
      const b = toBands(f.freq, 3, bands.current, 0.35, gain.current);
      const level = Math.min(1, f.level / lg.current.push(f.level));
      const s = sm.current;
      const ease = (p, v) => p + (v - p) * (v > p ? 0.35 : 0.08);
      s.l = ease(s.l, level * 0.75);
      s.a = ease(s.a, b[0]);
      s.b = ease(s.b, b[1]);
      s.c = ease(s.c, b[2]);
      el.style.setProperty("--l", s.l.toFixed(3));
      el.style.setProperty("--a", s.a.toFixed(3));
      el.style.setProperty("--b", s.b.toFixed(3));
      el.style.setProperty("--c", s.c.toFixed(3));
    });
    return /* @__PURE__ */ (0, import_jsx_runtime27.jsxs)("div", { ref: root, role: "img", "aria-label": al, className: cx("art-orb", className), "data-live": "false", style: { "--size": `${size}px`, ...style }, children: [
      /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { className: "art-orb__glow" }),
      /* @__PURE__ */ (0, import_jsx_runtime27.jsxs)("span", { className: "art-orb__body", children: [
        /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { className: "art-orb__blob art-orb__blob--a" }),
        /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { className: "art-orb__blob art-orb__blob--b" }),
        /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { className: "art-orb__blob art-orb__blob--c" }),
        /* @__PURE__ */ (0, import_jsx_runtime27.jsx)("span", { className: "art-orb__shine" })
      ] })
    ] });
  }
  var MIME = {
    audio: ["audio/webm;codecs=opus", "audio/mp4", "audio/webm", "audio/ogg;codecs=opus"],
    video: ["video/webm;codecs=vp9,opus", "video/webm;codecs=vp8,opus", "video/mp4", "video/webm"]
  };
  var pickMime = (kind) => typeof MediaRecorder === "undefined" ? void 0 : MIME[kind === "audio" ? "audio" : "video"].find((m) => MediaRecorder.isTypeSupported(m));
  function explain(e, kind) {
    const what = kind === "audio" ? "\u043C\u0438\u043A\u0440\u043E\u0444\u043E\u043D\u0443" : kind === "screen" ? "\u044D\u043A\u0440\u0430\u043D\u0443" : "\u043A\u0430\u043C\u0435\u0440\u0435";
    const name = e?.name;
    if (name === "NotAllowedError" || name === "SecurityError") return `\u041D\u0435\u0442 \u0434\u043E\u0441\u0442\u0443\u043F\u0430 \u043A ${what}. \u0420\u0430\u0437\u0440\u0435\u0448\u0438 \u0435\u0433\u043E \u0432 \u043D\u0430\u0441\u0442\u0440\u043E\u0439\u043A\u0430\u0445 \u0431\u0440\u0430\u0443\u0437\u0435\u0440\u0430.`;
    if (name === "NotFoundError" || name === "OverconstrainedError") return kind === "audio" ? "\u041D\u0435 \u043D\u0430\u0448\u043B\u0438 \u043C\u0438\u043A\u0440\u043E\u0444\u043E\u043D." : "\u041D\u0435 \u043D\u0430\u0448\u043B\u0438 \u043A\u0430\u043C\u0435\u0440\u0443.";
    if (name === "NotReadableError") return "\u0423\u0441\u0442\u0440\u043E\u0439\u0441\u0442\u0432\u043E \u0437\u0430\u043D\u044F\u0442\u043E \u0434\u0440\u0443\u0433\u0438\u043C \u043F\u0440\u0438\u043B\u043E\u0436\u0435\u043D\u0438\u0435\u043C.";
    if (name === "NoMedia") return "\u042D\u0442\u043E\u0442 \u0431\u0440\u0430\u0443\u0437\u0435\u0440 \u043D\u0435 \u0443\u043C\u0435\u0435\u0442 \u0437\u0430\u043F\u0438\u0441\u044B\u0432\u0430\u0442\u044C \u0437\u0434\u0435\u0441\u044C.";
    return "\u041D\u0435 \u043F\u043E\u043B\u0443\u0447\u0438\u043B\u043E\u0441\u044C \u043D\u0430\u0447\u0430\u0442\u044C \u0437\u0430\u043F\u0438\u0441\u044C. \u041F\u043E\u043F\u0440\u043E\u0431\u0443\u0439 \u0435\u0449\u0451 \u0440\u0430\u0437.";
  }
  async function defaultStream(kind, facing) {
    const md = navigator.mediaDevices;
    if (!md) throw Object.assign(new Error("no media"), { name: "NoMedia" });
    if (kind === "screen") return md.getDisplayMedia({ video: true, audio: true });
    if (kind === "audio") return md.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
    return md.getUserMedia({ audio: true, video: { facingMode: facing, width: { ideal: 1280 }, height: { ideal: 720 } } });
  }
  function useMediaRecorder({ kind, maxDuration, countdown = 0, getStream, onDone }) {
    const [state, setState] = (0, import_react25.useState)("idle");
    const [stream, setStream] = (0, import_react25.useState)(null);
    const [elapsed, setElapsed] = (0, import_react25.useState)(0);
    const [count, setCount] = (0, import_react25.useState)(0);
    const [result, setResult] = (0, import_react25.useState)(null);
    const [error, setError] = (0, import_react25.useState)(null);
    const [facing, setFacing] = (0, import_react25.useState)("user");
    const rec = (0, import_react25.useRef)(null);
    const chunks = (0, import_react25.useRef)([]);
    const clock = (0, import_react25.useRef)({ start: 0, paused: 0, pausedAt: 0 });
    const tick = (0, import_react25.useRef)();
    const cdTimer = (0, import_react25.useRef)();
    const streamRef = (0, import_react25.useRef)(null);
    const discard = (0, import_react25.useRef)(false);
    const doneRef = (0, import_react25.useRef)(onDone);
    doneRef.current = onDone;
    const now = () => {
      const c = clock.current;
      return (performance.now() - c.start - c.paused - (c.pausedAt ? performance.now() - c.pausedAt : 0)) / 1e3;
    };
    const release = (0, import_react25.useCallback)(() => {
      streamRef.current?.getTracks().forEach((t) => t.stop());
      streamRef.current = null;
      setStream(null);
    }, []);
    const open = (0, import_react25.useCallback)(
      async (face = facing) => {
        setError(null);
        setState("asking");
        try {
          const s = await (getStream ?? defaultStream)(kind, face);
          streamRef.current?.getTracks().forEach((t) => t.stop());
          streamRef.current = s;
          setStream(s);
          setState("preview");
          return s;
        } catch (e) {
          setError(explain(e, kind));
          setState("error");
          return null;
        }
      },
      [facing, getStream, kind]
    );
    const stop = (0, import_react25.useCallback)(() => {
      window.clearInterval(tick.current);
      window.clearInterval(cdTimer.current);
      if (rec.current && rec.current.state !== "inactive") rec.current.stop();
    }, []);
    const begin = (0, import_react25.useCallback)(
      (s) => {
        chunks.current = [];
        discard.current = false;
        const mime = pickMime(kind);
        let r;
        try {
          r = new MediaRecorder(s, mime ? { mimeType: mime } : void 0);
        } catch (e) {
          setError(explain(e, kind));
          setState("error");
          return;
        }
        rec.current = r;
        r.ondataavailable = (e) => e.data.size && chunks.current.push(e.data);
        r.onstop = () => {
          const duration = now();
          release();
          if (discard.current) {
            setState("idle");
            setElapsed(0);
            return;
          }
          const blob = new Blob(chunks.current, { type: r.mimeType || mime || "" });
          const url = URL.createObjectURL(blob);
          const res = { blob, url, duration };
          setResult(res);
          setState("done");
          doneRef.current?.(res);
        };
        s.getVideoTracks()[0]?.addEventListener("ended", () => stop());
        clock.current = { start: performance.now(), paused: 0, pausedAt: 0 };
        setElapsed(0);
        r.start(250);
        setState("recording");
        tick.current = window.setInterval(() => {
          const t = now();
          setElapsed(t);
          if (maxDuration && t >= maxDuration) stop();
        }, 100);
      },
      [kind, maxDuration, release, stop]
    );
    const start = (0, import_react25.useCallback)(async () => {
      if (result) {
        URL.revokeObjectURL(result.url);
        setResult(null);
      }
      const s = streamRef.current ?? await open();
      if (!s) return;
      if (countdown > 0) {
        setCount(countdown);
        setState("countdown");
        let c = countdown;
        cdTimer.current = window.setInterval(() => {
          c -= 1;
          if (c <= 0) {
            window.clearInterval(cdTimer.current);
            begin(s);
          } else setCount(c);
        }, 1e3);
      } else begin(s);
    }, [begin, countdown, open, result]);
    const pause = (0, import_react25.useCallback)(() => {
      if (rec.current?.state !== "recording") return;
      rec.current.pause();
      clock.current.pausedAt = performance.now();
      setState("paused");
    }, []);
    const resume = (0, import_react25.useCallback)(() => {
      if (rec.current?.state !== "paused") return;
      rec.current.resume();
      clock.current.paused += performance.now() - clock.current.pausedAt;
      clock.current.pausedAt = 0;
      setState("recording");
    }, []);
    const cancel = (0, import_react25.useCallback)(() => {
      discard.current = true;
      window.clearInterval(cdTimer.current);
      if (rec.current && rec.current.state !== "inactive") stop();
      else {
        release();
        setState("idle");
        setElapsed(0);
      }
    }, [release, stop]);
    const reset = (0, import_react25.useCallback)(() => {
      if (result) URL.revokeObjectURL(result.url);
      setResult(null);
      setElapsed(0);
      setError(null);
      release();
      setState("idle");
    }, [release, result]);
    const flip = (0, import_react25.useCallback)(() => {
      const f = facing === "user" ? "environment" : "user";
      setFacing(f);
      if (state === "preview") open(f);
    }, [facing, open, state]);
    (0, import_react25.useEffect)(
      () => () => {
        window.clearInterval(tick.current);
        window.clearInterval(cdTimer.current);
        discard.current = true;
        if (rec.current && rec.current.state !== "inactive") rec.current.stop();
        streamRef.current?.getTracks().forEach((t) => t.stop());
      },
      []
    );
    return { state, stream, elapsed, count, result, error, facing, open, start, stop, pause, resume, cancel, reset, flip };
  }
  function fakePeaks(seed, n) {
    let h = 0;
    for (let i = 0; i < seed.length; i++) h = h * 31 + seed.charCodeAt(i) | 0;
    return Array.from({ length: n }, (_, i) => {
      h = h * 1103515245 + 12345 | 0;
      return 0.25 + (h >>> 16 & 255) / 255 * 0.6 * Math.sin(Math.PI * (i + 1) / (n + 1));
    });
  }
  function AudioClip({ src, duration: known, bars = 48, onDelete, end, className }) {
    const audio = (0, import_react24.useRef)(null);
    const wave = (0, import_react24.useRef)(null);
    const [peaks, setPeaks] = (0, import_react24.useState)(() => fakePeaks(src, bars));
    const [dur, setDur] = (0, import_react24.useState)(known ?? 0);
    const [cur, setCur] = (0, import_react24.useState)(0);
    const [playing, setPlaying] = (0, import_react24.useState)(false);
    const raf = (0, import_react24.useRef)(0);
    (0, import_react24.useEffect)(() => {
      let alive = true;
      fetch(src).then((r) => r.arrayBuffer()).then((buf) => getAudioContext().decodeAudioData(buf)).then((ab) => {
        if (!alive) return;
        const d = ab.getChannelData(0);
        const step = Math.floor(d.length / bars) || 1;
        const out = [];
        for (let i = 0; i < bars; i++) {
          let m = 0;
          for (let k = i * step; k < Math.min(d.length, (i + 1) * step); k += 16) m = Math.max(m, Math.abs(d[k]));
          out.push(m);
        }
        const top = Math.max(...out, 0.01);
        setPeaks(out.map((v) => Math.max(0.08, Math.pow(v / top, 0.8))));
        if (!known) setDur(ab.duration);
      }).catch(() => {
      });
      return () => {
        alive = false;
      };
    }, [src, bars, known]);
    (0, import_react24.useEffect)(() => {
      if (!playing) return;
      const loop = () => {
        const a = audio.current;
        if (a) setCur(a.currentTime);
        raf.current = requestAnimationFrame(loop);
      };
      raf.current = requestAnimationFrame(loop);
      return () => cancelAnimationFrame(raf.current);
    }, [playing]);
    const toggle = () => {
      const a = audio.current;
      if (!a) return;
      if (a.paused) a.play().catch(() => {
      });
      else a.pause();
    };
    const seekTo = (e) => {
      const a = audio.current;
      const el = wave.current;
      if (!a || !el || !dur) return;
      const r = el.getBoundingClientRect();
      const p2 = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
      a.currentTime = p2 * dur;
      setCur(p2 * dur);
    };
    const p = dur ? Math.min(1, cur / dur) : 0;
    return /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("div", { className: cx("art-clip", className), "data-playing": playing || void 0, children: [
      /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(
        "audio",
        {
          ref: audio,
          src,
          preload: "metadata",
          onPlay: () => setPlaying(true),
          onPause: () => setPlaying(false),
          onEnded: () => {
            setPlaying(false);
            setCur(0);
          },
          onLoadedMetadata: (e) => {
            const d = e.currentTarget.duration;
            if (isFinite(d) && !known) setDur(d);
          }
        }
      ),
      /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("button", { type: "button", className: "art-clip__play", "aria-label": playing ? "\u041F\u0430\u0443\u0437\u0430" : "\u0421\u043B\u0443\u0448\u0430\u0442\u044C", onClick: toggle, children: [
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-clip__icon", "data-on": !playing, children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconPlay, {}) }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-clip__icon", "data-on": playing, children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconPause, {}) })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(
        "div",
        {
          ref: wave,
          className: "art-clip__wave",
          role: "slider",
          tabIndex: 0,
          "aria-label": "\u041F\u0435\u0440\u0435\u043C\u043E\u0442\u043A\u0430",
          "aria-valuemin": 0,
          "aria-valuemax": Math.round(dur),
          "aria-valuenow": Math.round(cur),
          "aria-valuetext": formatTime(cur),
          style: { "--p": `${p * 100}%` },
          onPointerDown: (e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            seekTo(e);
          },
          onPointerMove: (e) => {
            const r = e.currentTarget.getBoundingClientRect();
            e.currentTarget.style.setProperty("--hx", `${e.clientX - r.left}px`);
            if (e.buttons) seekTo(e);
          },
          onKeyDown: (e) => {
            const a = audio.current;
            if (!a || !dur) return;
            const d = e.key === "ArrowRight" ? 2 : e.key === "ArrowLeft" ? -2 : 0;
            if (!d) return;
            e.preventDefault();
            a.currentTime = Math.min(dur, Math.max(0, a.currentTime + d));
            setCur(a.currentTime);
          },
          children: [0, 1].map((layer) => /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: layer ? "art-clip__fill" : "art-clip__base", "aria-hidden": "true", children: peaks.map((v, i) => /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("i", { style: { "--v": v } }, i)) }, layer))
        }
      ),
      /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-clip__time", children: formatTime(playing || cur ? cur : dur) }),
      onDelete && /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-clip__x", "aria-label": "\u0423\u0434\u0430\u043B\u0438\u0442\u044C \u0437\u0430\u043F\u0438\u0441\u044C", onClick: onDelete, children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconTrash, {}) }),
      end
    ] });
  }
  function VoiceRecorder({ maxDuration = 120, getStream, onDone, onUse, useLabel = "\u0418\u0441\u043F\u043E\u043B\u044C\u0437\u043E\u0432\u0430\u0442\u044C", idleLabel = "\u0417\u0430\u043F\u0438\u0448\u0438 \u0433\u043E\u043B\u043E\u0441", idleHint, className }) {
    const r = useMediaRecorder({ kind: "audio", maxDuration, getStream, onDone });
    const live = r.state === "recording" || r.state === "paused";
    const left = maxDuration - r.elapsed;
    const hint = (0, import_react24.useMemo)(() => idleHint ?? `\u0414\u043E ${maxDuration >= 60 ? `${Math.round(maxDuration / 60)} \u043C\u0438\u043D` : `${maxDuration} \u0441`}`, [idleHint, maxDuration]);
    return /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("div", { className: cx("art-voice", className), "data-state": r.state, children: [
      (r.state === "idle" || r.state === "asking" || r.state === "preview") && /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("div", { className: "art-voice__idle", children: [
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-voice__mic", "aria-label": typeof idleLabel === "string" ? idleLabel : "\u0417\u0430\u043F\u0438\u0441\u0430\u0442\u044C", onClick: r.start, disabled: r.state === "asking", children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconMic, {}) }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("span", { className: "art-voice__text", children: [
          /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-voice__label", children: r.state === "asking" ? "\u0416\u0434\u0451\u043C \u0434\u043E\u0441\u0442\u0443\u043F \u043A \u043C\u0438\u043A\u0440\u043E\u0444\u043E\u043D\u0443\u2026" : idleLabel }),
          /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-voice__hint", children: hint })
        ] })
      ] }, "idle"),
      live && /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("div", { className: "art-voice__live", children: [
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-voice__btn", "aria-label": "\u041E\u0442\u043C\u0435\u043D\u0438\u0442\u044C \u0437\u0430\u043F\u0438\u0441\u044C", onClick: r.cancel, children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconTrash, {}) }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("span", { className: "art-voice__rec", "data-paused": r.state === "paused" || void 0, children: [
          /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-voice__dot" }),
          /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { className: "art-voice__time", children: formatTime(r.elapsed) })
        ] }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(AudioBars, { source: r.state === "recording" ? r.stream : null, bars: 36, height: 32, barWidth: 3, gap: 2, className: "art-voice__bars" }),
        left <= 10 && /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("span", { className: "art-voice__left", children: [
          "\u0435\u0449\u0451 ",
          Math.max(0, Math.ceil(left)),
          " \u0441"
        ] }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(
          "button",
          {
            type: "button",
            className: "art-voice__btn",
            "aria-label": r.state === "paused" ? "\u041F\u0440\u043E\u0434\u043E\u043B\u0436\u0438\u0442\u044C" : "\u041F\u0430\u0443\u0437\u0430",
            onClick: r.state === "paused" ? r.resume : r.pause,
            children: r.state === "paused" ? /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconMic, {}) : /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconPause, {})
          }
        ),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-voice__stop", "aria-label": "\u0413\u043E\u0442\u043E\u0432\u043E", onClick: r.stop, children: /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(IconCheck, {}) })
      ] }, "live"),
      r.state === "done" && r.result && /* @__PURE__ */ (0, import_jsx_runtime28.jsx)(
        AudioClip,
        {
          src: r.result.url,
          duration: r.result.duration,
          onDelete: r.reset,
          className: "art-voice__clip",
          end: onUse && /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-voice__use", onClick: () => r.result && onUse(r.result), children: useLabel })
        },
        r.result.url
      ),
      r.state === "error" && /* @__PURE__ */ (0, import_jsx_runtime28.jsxs)("div", { className: "art-voice__error", role: "alert", children: [
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("span", { children: r.error }),
        /* @__PURE__ */ (0, import_jsx_runtime28.jsx)("button", { type: "button", className: "art-voice__retry", onClick: r.start, children: "\u0415\u0449\u0451 \u0440\u0430\u0437" })
      ] }, "err")
    ] });
  }
  function VideoRecorder({ source = "camera", maxDuration = 30, countdown = 3, ratio = "16 / 9", getStream, onDone, onUse, useLabel = "\u0418\u0441\u043F\u043E\u043B\u044C\u0437\u043E\u0432\u0430\u0442\u044C", mirror: mirrorProp = true, className }) {
    const kind = source === "screen" ? "screen" : "video";
    const r = useMediaRecorder({ kind, maxDuration, countdown, getStream, onDone });
    const live = (0, import_react26.useRef)(null);
    const play = (0, import_react26.useRef)(null);
    const [playing, setPlaying] = (0, import_react26.useState)(false);
    const [pp, setPp] = (0, import_react26.useState)(0);
    (0, import_react26.useEffect)(() => {
      if (live.current) live.current.srcObject = r.stream;
    }, [r.stream]);
    const rec = r.state === "recording" || r.state === "paused";
    const hasStream = r.state === "preview" || r.state === "countdown" || rec;
    const mirror = mirrorProp && kind === "video" && r.facing === "user";
    return /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: cx("art-vrec", className), "data-state": r.state, style: { "--ratio": ratio }, children: [
      /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: "art-vrec__stage", children: [
        /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("video", { ref: live, className: "art-vrec__video", "data-mirror": mirror || void 0, "data-on": hasStream || void 0, autoPlay: true, muted: true, playsInline: true }),
        r.state === "done" && r.result && /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(
          "video",
          {
            ref: play,
            className: "art-vrec__video art-vrec__playback",
            "data-on": true,
            src: r.result.url,
            playsInline: true,
            onPlay: () => setPlaying(true),
            onPause: () => setPlaying(false),
            onEnded: () => setPlaying(false),
            onTimeUpdate: (e) => {
              const d = isFinite(e.currentTarget.duration) ? e.currentTarget.duration : r.result?.duration || 1;
              setPp(e.currentTarget.currentTime / d);
            },
            onClick: (e) => e.currentTarget.paused ? e.currentTarget.play() : e.currentTarget.pause()
          },
          r.result.url
        ),
        (r.state === "idle" || r.state === "asking" || r.state === "error") && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: "art-vrec__empty", children: [
          /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__empty-icon", children: kind === "screen" ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconScreen, {}) : /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconCamera, {}) }),
          r.state === "error" ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__msg", role: "alert", children: r.error }) : /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("span", { className: "art-vrec__msg", children: [
            kind === "screen" ? "\u0417\u0430\u043F\u0438\u0448\u0438 \u044D\u043A\u0440\u0430\u043D \u0441\u043E \u0437\u0432\u0443\u043A\u043E\u043C" : "\u0417\u0430\u043F\u0438\u0448\u0438 \u0432\u0438\u0434\u0435\u043E \u0441 \u043A\u0430\u043C\u0435\u0440\u044B",
            /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("small", { children: [
              "\u0434\u043E ",
              maxDuration,
              " \u0441"
            ] })
          ] }),
          /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__cta", onClick: () => r.open(), disabled: r.state === "asking", children: r.state === "asking" ? "\u0416\u0434\u0451\u043C \u0434\u043E\u0441\u0442\u0443\u043F\u2026" : r.state === "error" ? "\u0415\u0449\u0451 \u0440\u0430\u0437" : kind === "screen" ? "\u0412\u044B\u0431\u0440\u0430\u0442\u044C \u044D\u043A\u0440\u0430\u043D" : "\u0412\u043A\u043B\u044E\u0447\u0438\u0442\u044C \u043A\u0430\u043C\u0435\u0440\u0443" })
        ] }),
        r.state === "countdown" && /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("div", { className: "art-vrec__count", "aria-live": "assertive", children: /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { children: r.count }, r.count) }),
        (rec || r.state === "preview") && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: "art-vrec__top", children: [
          /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("span", { className: "art-vrec__rec", "data-on": rec || void 0, "data-paused": r.state === "paused" || void 0, children: [
            /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__dot" }),
            rec ? formatTime(r.elapsed) : "\u0413\u043E\u0442\u043E\u0432\u043E \u043A \u0437\u0430\u043F\u0438\u0441\u0438",
            rec && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("span", { className: "art-vrec__max", children: [
              "/ ",
              formatTime(maxDuration)
            ] })
          ] }),
          r.stream && r.stream.getAudioTracks().length > 0 && /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(MicLevel, { source: r.stream, className: "art-vrec__mic" })
        ] }),
        r.state === "done" && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)(import_jsx_runtime29.Fragment, { children: [
          /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__bigplay", "data-hidden": playing || void 0, "aria-label": "\u0421\u043C\u043E\u0442\u0440\u0435\u0442\u044C", onClick: () => play.current?.play(), children: /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconPlay, {}) }),
          /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__progress", style: { "--p": `${pp * 100}%` } })
        ] })
      ] }),
      (hasStream || r.state === "done") && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: "art-vrec__bar", children: [
        /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("div", { className: "art-vrec__side", children: r.state === "done" ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__ghost", onClick: r.reset, children: "\u041F\u0435\u0440\u0435\u0441\u043D\u044F\u0442\u044C" }) : kind === "video" && !rec ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__round", "aria-label": "\u0421\u043C\u0435\u043D\u0438\u0442\u044C \u043A\u0430\u043C\u0435\u0440\u0443", onClick: r.flip, disabled: r.state === "countdown", children: /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconFlip, {}) }) : /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__ghost", onClick: r.cancel, children: "\u041E\u0442\u043C\u0435\u043D\u0430" }) }),
        r.state !== "done" ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(
          "button",
          {
            type: "button",
            className: "art-vrec__shutter",
            "data-rec": rec || r.state === "countdown" || void 0,
            "aria-label": rec ? "\u041E\u0441\u0442\u0430\u043D\u043E\u0432\u0438\u0442\u044C \u0437\u0430\u043F\u0438\u0441\u044C" : "\u041D\u0430\u0447\u0430\u0442\u044C \u0437\u0430\u043F\u0438\u0441\u044C",
            onClick: rec ? r.stop : r.start,
            disabled: r.state === "countdown",
            style: { "--p": `${Math.min(1, r.elapsed / maxDuration) * 100}%` },
            children: /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__shutter-core" })
          }
        ) : /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("span", { className: "art-vrec__len", children: formatTime(r.result?.duration ?? 0) }),
        /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("div", { className: "art-vrec__side art-vrec__side--end", children: [
          rec && /* @__PURE__ */ (0, import_jsx_runtime29.jsx)("button", { type: "button", className: "art-vrec__round", "aria-label": r.state === "paused" ? "\u041F\u0440\u043E\u0434\u043E\u043B\u0436\u0438\u0442\u044C" : "\u041F\u0430\u0443\u0437\u0430", onClick: r.state === "paused" ? r.resume : r.pause, children: r.state === "paused" ? /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconPlay, {}) : /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconPause, {}) }),
          r.state === "done" && onUse && /* @__PURE__ */ (0, import_jsx_runtime29.jsxs)("button", { type: "button", className: "art-vrec__use", onClick: () => r.result && onUse(r.result), children: [
            /* @__PURE__ */ (0, import_jsx_runtime29.jsx)(IconCheck, {}),
            " ",
            useLabel
          ] })
        ] })
      ] })
    ] });
  }
  function usePresence(open, exitMs = 260) {
    const [mounted, setMounted] = (0, import_react28.useState)(open);
    const [shown, setShown] = (0, import_react28.useState)(open);
    (0, import_react28.useEffect)(() => {
      if (open) {
        setMounted(true);
        let b = 0;
        const a = requestAnimationFrame(() => {
          b = requestAnimationFrame(() => setShown(true));
        });
        return () => {
          cancelAnimationFrame(a);
          cancelAnimationFrame(b);
        };
      }
      setShown(false);
      const t = window.setTimeout(() => setMounted(false), exitMs);
      return () => window.clearTimeout(t);
    }, [open, exitMs]);
    return { mounted, shown };
  }
  function Portal({ children }) {
    const [el] = (0, import_react29.useState)(() => {
      if (typeof document === "undefined") return null;
      const d = document.createElement("div");
      d.className = "art-portal";
      return d;
    });
    (0, import_react29.useLayoutEffect)(() => {
      if (!el) return;
      const acc = document.querySelector("[data-accent]")?.getAttribute("data-accent");
      if (acc) el.setAttribute("data-accent", acc);
      document.body.appendChild(el);
      return () => el.remove();
    }, [el]);
    return el ? (0, import_react_dom.createPortal)(children, el) : null;
  }
  var FOCUSABLE = 'a[href],button:not([disabled]),input:not([disabled]),textarea:not([disabled]),select:not([disabled]),[tabindex]:not([tabindex="-1"])';
  function Modal({ open, onOpenChange, title, description, footer, size = "md", dismissable = true, media, className, children }) {
    const { mounted, shown } = usePresence(open, 320);
    const panel = (0, import_react27.useRef)(null);
    const back = (0, import_react27.useRef)(null);
    const tid = (0, import_react27.useId)();
    const did = (0, import_react27.useId)();
    (0, import_react27.useEffect)(() => {
      if (!open) return;
      const k = (e) => e.key === "Escape" && onOpenChange(false);
      document.addEventListener("keydown", k);
      return () => document.removeEventListener("keydown", k);
    }, [open, onOpenChange]);
    (0, import_react27.useEffect)(() => {
      if (!open || !mounted) return;
      back.current = document.activeElement;
      const html = document.documentElement;
      const prev = html.style.overflow;
      const sbw = window.innerWidth - html.clientWidth;
      html.style.overflow = "hidden";
      if (sbw) html.style.paddingRight = `${sbw}px`;
      const id = requestAnimationFrame(() => {
        const first = panel.current?.querySelector("[data-autofocus]") ?? panel.current?.querySelector(FOCUSABLE);
        (first ?? panel.current)?.focus({ preventScroll: true });
      });
      return () => {
        cancelAnimationFrame(id);
        html.style.overflow = prev;
        html.style.paddingRight = "";
        back.current?.focus?.({ preventScroll: true });
      };
    }, [open, mounted]);
    if (!mounted) return null;
    return /* @__PURE__ */ (0, import_jsx_runtime30.jsx)(Portal, { children: /* @__PURE__ */ (0, import_jsx_runtime30.jsxs)("div", { className: "art-modal", "data-shown": shown || void 0, children: [
      /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("div", { className: "art-modal__backdrop", onClick: () => dismissable && onOpenChange(false) }),
      /* @__PURE__ */ (0, import_jsx_runtime30.jsxs)(
        "div",
        {
          ref: panel,
          role: "dialog",
          "aria-modal": "true",
          "aria-labelledby": title ? tid : void 0,
          "aria-describedby": description ? did : void 0,
          tabIndex: -1,
          className: cx("art-modal__panel", `art-modal__panel--${size}`, className),
          onKeyDown: (e) => {
            if (e.key !== "Tab" || !panel.current) return;
            const list = [...panel.current.querySelectorAll(FOCUSABLE)];
            if (!list.length) return;
            const first = list[0];
            const last = list[list.length - 1];
            if (e.shiftKey && document.activeElement === first) {
              e.preventDefault();
              last.focus();
            } else if (!e.shiftKey && document.activeElement === last) {
              e.preventDefault();
              first.focus();
            }
          },
          children: [
            media && /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("div", { className: "art-modal__media", children: media }),
            /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("button", { type: "button", className: "art-modal__close", "aria-label": "\u0417\u0430\u043A\u0440\u044B\u0442\u044C", onClick: () => onOpenChange(false), children: /* @__PURE__ */ (0, import_jsx_runtime30.jsx)(IconClose, {}) }),
            (title || description) && /* @__PURE__ */ (0, import_jsx_runtime30.jsxs)("div", { className: "art-modal__head", children: [
              title && /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("h2", { id: tid, className: "art-modal__title", children: title }),
              description && /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("p", { id: did, className: "art-modal__desc", children: description })
            ] }),
            children && /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("div", { className: "art-modal__body", children }),
            footer && /* @__PURE__ */ (0, import_jsx_runtime30.jsx)("div", { className: "art-modal__foot", children: footer })
          ]
        }
      )
    ] }) });
  }
  var ToastCtx = (0, import_react30.createContext)(null);
  function useToast() {
    const c = (0, import_react30.useContext)(ToastCtx);
    if (!c) throw new Error("useToast: \u043E\u0431\u0435\u0440\u043D\u0438 \u043F\u0440\u0438\u043B\u043E\u0436\u0435\u043D\u0438\u0435 \u0432 <ToastProvider>");
    return c;
  }
  var ICON = {
    neutral: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(IconInfo, {}),
    accent: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(IconInfo, {}),
    success: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(IconCheck, {}),
    danger: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(IconInfo, {})
  };
  function ToastProvider({ children, max = 4 }) {
    const [items, setItems] = (0, import_react30.useState)([]);
    const [hover, setHover] = (0, import_react30.useState)(false);
    const seq = (0, import_react30.useRef)(0);
    const dismiss = (0, import_react30.useCallback)((id) => {
      setItems((l) => l.map((t) => t.id === id ? { ...t, leaving: true } : t));
      window.setTimeout(() => setItems((l) => l.filter((t) => t.id !== id)), 260);
    }, []);
    const toast = (0, import_react30.useCallback)(
      (o) => {
        const id = ++seq.current;
        setItems((l) => [...l, { ...o, id }].slice(-max));
        return id;
      },
      [max]
    );
    const api = (0, import_react30.useMemo)(() => ({ toast, dismiss }), [toast, dismiss]);
    const live = items.filter((t) => !t.leaving);
    return /* @__PURE__ */ (0, import_jsx_runtime31.jsxs)(ToastCtx.Provider, { value: api, children: [
      children,
      /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(Portal, { children: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("ol", { className: "art-toasts", "data-expanded": hover || void 0, "aria-live": "polite", onMouseEnter: () => setHover(true), onMouseLeave: () => setHover(false), children: items.map((t) => {
        const depth = t.leaving ? 0 : live.length - 1 - live.findIndex((x) => x.id === t.id);
        return /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(ToastView, { t, depth, paused: hover, onClose: () => dismiss(t.id) }, t.id);
      }) }) })
    ] });
  }
  function ToastView({ t, depth, paused, onClose }) {
    const tone = t.tone ?? "neutral";
    const duration = t.duration ?? 4500;
    const left = (0, import_react30.useRef)(duration);
    const [entered, setEntered] = (0, import_react30.useState)(false);
    (0, import_react30.useEffect)(() => {
      const id = requestAnimationFrame(() => requestAnimationFrame(() => setEntered(true)));
      return () => cancelAnimationFrame(id);
    }, []);
    (0, import_react30.useEffect)(() => {
      if (!duration || paused || t.leaving) return;
      const start = performance.now();
      const timer = window.setTimeout(onClose, left.current);
      return () => {
        window.clearTimeout(timer);
        left.current -= performance.now() - start;
      };
    }, [duration, paused, onClose, t.leaving]);
    return /* @__PURE__ */ (0, import_jsx_runtime31.jsxs)(
      "li",
      {
        className: cx("art-toast", `art-toast--${tone}`),
        "data-entered": entered || void 0,
        "data-leaving": t.leaving || void 0,
        style: { "--d": depth },
        "aria-hidden": depth > 2 || void 0,
        children: [
          /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("span", { className: "art-toast__icon", children: t.icon ?? ICON[tone] }),
          /* @__PURE__ */ (0, import_jsx_runtime31.jsxs)("span", { className: "art-toast__text", children: [
            /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("span", { className: "art-toast__title", children: t.title }),
            t.description && /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("span", { className: "art-toast__desc", children: t.description })
          ] }),
          t.action && /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(
            "button",
            {
              type: "button",
              className: "art-toast__action",
              onClick: () => {
                t.action?.onClick();
                onClose();
              },
              children: t.action.label
            }
          ),
          /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("button", { type: "button", className: "art-toast__x", "aria-label": "\u0417\u0430\u043A\u0440\u044B\u0442\u044C", onClick: onClose, children: /* @__PURE__ */ (0, import_jsx_runtime31.jsx)(IconClose, {}) }),
          duration > 0 && /* @__PURE__ */ (0, import_jsx_runtime31.jsx)("span", { className: "art-toast__timer", "data-paused": paused || void 0, style: { animationDuration: `${duration}ms` } })
        ]
      }
    );
  }
  var warmUntil = 0;
  function Tooltip({ content, children, side = "top", shortcut, delay = 500, className }) {
    const [open, setOpen] = (0, import_react31.useState)(false);
    const timer = (0, import_react31.useRef)();
    const id = (0, import_react31.useId)();
    const show = () => {
      window.clearTimeout(timer.current);
      const wait = performance.now() < warmUntil ? 0 : delay;
      timer.current = window.setTimeout(() => setOpen(true), wait);
    };
    const hide = () => {
      window.clearTimeout(timer.current);
      if (open) warmUntil = performance.now() + 600;
      setOpen(false);
    };
    (0, import_react31.useEffect)(() => () => window.clearTimeout(timer.current), []);
    (0, import_react31.useEffect)(() => {
      if (!open) return;
      const k = (e) => e.key === "Escape" && setOpen(false);
      document.addEventListener("keydown", k);
      return () => document.removeEventListener("keydown", k);
    }, [open]);
    const p = children.props;
    return /* @__PURE__ */ (0, import_jsx_runtime32.jsxs)("span", { className: "art-tip-anchor", onPointerEnter: show, onPointerLeave: hide, onFocus: show, onBlur: hide, onPointerDown: hide, children: [
      (0, import_react31.cloneElement)(children, { "aria-describedby": open ? id : p["aria-describedby"] }),
      /* @__PURE__ */ (0, import_jsx_runtime32.jsxs)("span", { id, role: "tooltip", className: cx("art-tip", className), "data-side": side, "data-open": open || void 0, children: [
        content,
        shortcut && /* @__PURE__ */ (0, import_jsx_runtime32.jsx)("kbd", { className: "art-tip__kbd", children: shortcut })
      ] })
    ] });
  }
  function MenuPanelView({ items, onClose, className, style, shown }) {
    const root = (0, import_react32.useRef)(null);
    const track = useHoverTrack("y");
    const focusAt = (dir) => {
      const list = [...root.current?.querySelectorAll(".art-dmenu__item:not(:disabled)") ?? []];
      if (!list.length) return;
      const i = list.indexOf(document.activeElement);
      const n = dir === 0 ? 0 : (i + dir + list.length) % list.length;
      list[n].focus();
    };
    (0, import_react32.useEffect)(() => {
      const id = requestAnimationFrame(() => focusAt(0));
      return () => cancelAnimationFrame(id);
    }, []);
    const onKey = (e) => {
      if (e.key === "ArrowDown") e.preventDefault(), focusAt(1);
      else if (e.key === "ArrowUp") e.preventDefault(), focusAt(-1);
      else if (e.key === "Escape" || e.key === "Tab") e.preventDefault(), onClose();
    };
    return /* @__PURE__ */ (0, import_jsx_runtime33.jsxs)("div", { ref: root, role: "menu", className: cx("art-dmenu", className), "data-shown": shown || void 0, style, onKeyDown: onKey, onMouseLeave: track.onLeave, children: [
      /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("span", { className: "art-dmenu__track", ...track.trackProps }),
      items.map(
        (it, i) => it.type === "separator" ? /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("div", { role: "separator", className: "art-dmenu__sep" }, i) : it.type === "label" ? /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("div", { className: "art-dmenu__label", children: it.label }, i) : /* @__PURE__ */ (0, import_jsx_runtime33.jsxs)(
          "button",
          {
            type: "button",
            role: "menuitem",
            className: "art-dmenu__item",
            "data-danger": it.danger || void 0,
            disabled: it.disabled,
            onMouseEnter: track.onItemEnter,
            onFocus: (e) => track.onItemEnter(e),
            onClick: () => {
              it.onSelect?.();
              onClose();
            },
            children: [
              it.icon && /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("span", { className: "art-dmenu__icon", children: it.icon }),
              /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("span", { className: "art-dmenu__text", children: it.label }),
              it.shortcut && /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("kbd", { className: "art-dmenu__kbd", children: it.shortcut })
            ]
          },
          i
        )
      )
    ] });
  }
  function DropdownMenu({ trigger, items, align = "start", width = 220 }) {
    const [open, setOpen] = (0, import_react32.useState)(false);
    const { mounted, shown } = usePresence(open, 200);
    const root = (0, import_react32.useRef)(null);
    const close = (0, import_react32.useCallback)(() => {
      setOpen(false);
      root.current?.firstElementChild?.focus();
    }, []);
    (0, import_react32.useEffect)(() => {
      if (!open) return;
      const down = (e) => !root.current?.contains(e.target) && setOpen(false);
      document.addEventListener("pointerdown", down);
      return () => document.removeEventListener("pointerdown", down);
    }, [open]);
    return /* @__PURE__ */ (0, import_jsx_runtime33.jsxs)("span", { ref: root, className: "art-dmenu-anchor", children: [
      (0, import_react32.cloneElement)(trigger, {
        onClick: (e) => {
          trigger.props.onClick?.(e);
          setOpen((o) => !o);
        },
        "aria-expanded": open,
        "aria-haspopup": "menu"
      }),
      mounted && /* @__PURE__ */ (0, import_jsx_runtime33.jsx)(MenuPanelView, { items, onClose: close, shown, className: "art-dmenu--drop", style: { width, [align === "end" ? "right" : "left"]: 0 } })
    ] });
  }
  function ContextMenu({ items, children, width = 220 }) {
    const [pos, setPos] = (0, import_react32.useState)(null);
    const { mounted, shown } = usePresence(Boolean(pos), 200);
    const panel = (0, import_react32.useRef)(null);
    (0, import_react32.useEffect)(() => {
      if (!pos) return;
      const down = (e) => !panel.current?.contains(e.target) && setPos(null);
      const scroll = () => setPos(null);
      document.addEventListener("pointerdown", down);
      window.addEventListener("scroll", scroll, true);
      return () => {
        document.removeEventListener("pointerdown", down);
        window.removeEventListener("scroll", scroll, true);
      };
    }, [pos]);
    const [fit, setFit] = (0, import_react32.useState)({ x: 0, y: 0 });
    (0, import_react32.useLayoutEffect)(() => {
      if (!pos || !panel.current) return;
      const r = panel.current.getBoundingClientRect();
      const x = pos.x + r.width > window.innerWidth - 8 ? Math.max(8, pos.x - r.width) : pos.x;
      const y = pos.y + r.height > window.innerHeight - 8 ? Math.max(8, pos.y - r.height) : pos.y;
      setFit({ x, y });
    }, [pos, mounted]);
    const p = children.props;
    return /* @__PURE__ */ (0, import_jsx_runtime33.jsxs)(import_jsx_runtime33.Fragment, { children: [
      (0, import_react32.cloneElement)(children, {
        onContextMenu: (e) => {
          p.onContextMenu?.(e);
          e.preventDefault();
          setPos({ x: e.clientX, y: e.clientY });
        }
      }),
      mounted && /* @__PURE__ */ (0, import_jsx_runtime33.jsx)(Portal, { children: /* @__PURE__ */ (0, import_jsx_runtime33.jsx)("div", { ref: panel, className: "art-dmenu-fixed", style: { left: fit.x, top: fit.y, width }, children: /* @__PURE__ */ (0, import_jsx_runtime33.jsx)(MenuPanelView, { items, onClose: () => setPos(null), shown }) }) })
    ] });
  }
  function Accordion({ items, multiple, defaultValue = [], className }) {
    const [open, setOpen] = (0, import_react33.useState)(defaultValue);
    const base = (0, import_react33.useId)();
    const toggle = (v) => setOpen((o) => o.includes(v) ? o.filter((x) => x !== v) : multiple ? [...o, v] : [v]);
    return /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("div", { className: cx("art-acc", className), children: items.map((it) => {
      const on = open.includes(it.value);
      const hid = `${base}-${it.value}-h`;
      const pid = `${base}-${it.value}-p`;
      return /* @__PURE__ */ (0, import_jsx_runtime34.jsxs)("div", { className: "art-acc__item", "data-open": on || void 0, children: [
        /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("h3", { className: "art-acc__h", children: /* @__PURE__ */ (0, import_jsx_runtime34.jsxs)("button", { type: "button", id: hid, className: "art-acc__btn", "aria-expanded": on, "aria-controls": pid, onClick: () => toggle(it.value), children: [
          /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("span", { children: it.title }),
          /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("span", { className: "art-acc__plus", "aria-hidden": "true" })
        ] }) }),
        /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("div", { id: pid, role: "region", "aria-labelledby": hid, className: "art-acc__panel", ...on ? {} : { inert: "" }, children: /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("div", { className: "art-acc__inner", children: /* @__PURE__ */ (0, import_jsx_runtime34.jsx)("div", { className: "art-acc__content", children: it.content }) }) })
      ] }, it.value);
    }) });
  }
  function PricingCard({ name, price, period = "/\u043C\u0435\u0441", currency = "$", oldPrice, description, features = [], action, badge, featured, className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)("div", { className: cx("art-price", featured && "art-price--featured", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)("div", { className: "art-price__head", children: [
        /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("span", { className: "art-price__name", children: name }),
        badge
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)("div", { className: "art-price__amount", children: [
        /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("span", { className: "art-price__value", children: typeof price === "number" ? /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)(import_jsx_runtime35.Fragment, { children: [
          /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("span", { className: "art-price__cur", children: currency }),
          price
        ] }) : price }, String(price)),
        typeof price === "number" && /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("span", { className: "art-price__period", children: period }),
        oldPrice !== void 0 && /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)("s", { className: "art-price__old", children: [
          currency,
          oldPrice
        ] })
      ] }),
      description && /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("p", { className: "art-price__desc", children: description }),
      action && /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("div", { className: "art-price__action", children: action }),
      features.length > 0 && /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("ul", { className: "art-price__list", children: features.map((f, i) => /* @__PURE__ */ (0, import_jsx_runtime35.jsxs)("li", { children: [
        /* @__PURE__ */ (0, import_jsx_runtime35.jsx)(IconCheck, {}),
        /* @__PURE__ */ (0, import_jsx_runtime35.jsx)("span", { children: f })
      ] }, i)) })
    ] });
  }
  function Footer({ brand, tagline, columns, bottom, end, className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("footer", { className: cx("art-footer", className), children: [
      /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("div", { className: "art-footer__top", children: [
        (brand || tagline) && /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("div", { className: "art-footer__brand", children: [
          brand,
          tagline && /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("p", { className: "art-footer__tagline", children: tagline })
        ] }),
        /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("div", { className: "art-footer__cols", style: { "--cols": columns.length }, children: columns.map((c, i) => /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("nav", { className: "art-footer__col", "aria-label": typeof c.title === "string" ? c.title : void 0, children: [
          /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("span", { className: "art-footer__title", children: c.title }),
          /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("ul", { children: c.links.map((l, j) => /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("li", { children: /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("a", { className: "art-footer__link", href: l.href, children: [
            /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("span", { children: l.label }),
            l.badge
          ] }) }, j)) })
        ] }, i)) })
      ] }),
      (bottom || end) && /* @__PURE__ */ (0, import_jsx_runtime36.jsxs)("div", { className: "art-footer__bottom", children: [
        /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("div", { className: "art-footer__legal", children: bottom }),
        end && /* @__PURE__ */ (0, import_jsx_runtime36.jsx)("div", { className: "art-footer__end", children: end })
      ] })
    ] });
  }
  function EmptyState({ icon, title, description, action, size = "md", className }) {
    return /* @__PURE__ */ (0, import_jsx_runtime37.jsxs)("div", { className: cx("art-empty", `art-empty--${size}`, className), children: [
      icon && /* @__PURE__ */ (0, import_jsx_runtime37.jsxs)("span", { className: "art-empty__art", "aria-hidden": "true", children: [
        /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("span", { className: "art-empty__ring" }),
        /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("span", { className: "art-empty__ring art-empty__ring--2" }),
        /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("span", { className: "art-empty__icon", children: icon })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("span", { className: "art-empty__title", children: title }),
      description && /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("span", { className: "art-empty__desc", children: description }),
      action && /* @__PURE__ */ (0, import_jsx_runtime37.jsx)("div", { className: "art-empty__action", children: action })
    ] });
  }
  var HUES = [38, 12, 330, 265, 200, 160];
  var initials = (n = "") => n.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]?.toUpperCase()).join("") || "?";
  function Avatar({ src, name, size = 32, status, square, className, style }) {
    const [broken, setBroken] = (0, import_react34.useState)(false);
    let h = 0;
    for (const ch of name ?? "") h = h * 31 + ch.charCodeAt(0) | 0;
    const hue = HUES[Math.abs(h) % HUES.length];
    return /* @__PURE__ */ (0, import_jsx_runtime38.jsxs)(
      "span",
      {
        className: cx("art-avatar", square && "art-avatar--square", className),
        style: { "--s": `${size}px`, "--hue": hue, ...style },
        title: name,
        children: [
          src && !broken ? /* @__PURE__ */ (0, import_jsx_runtime38.jsx)("img", { src, alt: name ?? "", onError: () => setBroken(true) }) : /* @__PURE__ */ (0, import_jsx_runtime38.jsx)("span", { className: "art-avatar__in", children: initials(name) }),
          status && /* @__PURE__ */ (0, import_jsx_runtime38.jsx)("span", { className: "art-avatar__status", "data-status": status, "aria-label": status === "online" ? "\u0432 \u0441\u0435\u0442\u0438" : status === "busy" ? "\u0437\u0430\u043D\u044F\u0442" : "\u043E\u0442\u043E\u0448\u0451\u043B" })
        ]
      }
    );
  }
  function AvatarGroup({ children, max = 4, size = 32, className }) {
    const shown = children.slice(0, max);
    const rest = children.length - shown.length;
    return /* @__PURE__ */ (0, import_jsx_runtime38.jsxs)("span", { className: cx("art-avatars", className), style: { "--s": `${size}px` }, children: [
      shown,
      rest > 0 && /* @__PURE__ */ (0, import_jsx_runtime38.jsxs)("span", { className: "art-avatar art-avatar--more", style: { "--s": `${size}px` }, children: [
        "+",
        rest
      ] })
    ] });
  }
  function Progress({ value, size = "md", label, showValue, tone = "accent", className }) {
    const ind = value === void 0;
    const pct = ind ? 0 : Math.round(Math.min(1, Math.max(0, value)) * 100);
    return /* @__PURE__ */ (0, import_jsx_runtime39.jsxs)("div", { className: cx("art-progress", `art-progress--${size}`, `art-progress--${tone}`, className), children: [
      (label || showValue) && /* @__PURE__ */ (0, import_jsx_runtime39.jsxs)("div", { className: "art-progress__head", children: [
        /* @__PURE__ */ (0, import_jsx_runtime39.jsx)("span", { children: label }),
        showValue && !ind && /* @__PURE__ */ (0, import_jsx_runtime39.jsxs)("span", { className: "art-progress__pct", children: [
          pct,
          "%"
        ] })
      ] }),
      /* @__PURE__ */ (0, import_jsx_runtime39.jsx)(
        "div",
        {
          className: "art-progress__track",
          role: "progressbar",
          "aria-valuemin": 0,
          "aria-valuemax": 100,
          "aria-valuenow": ind ? void 0 : pct,
          "data-indeterminate": ind || void 0,
          style: { "--p": `${pct}%` },
          children: /* @__PURE__ */ (0, import_jsx_runtime39.jsx)("span", { className: "art-progress__fill" })
        }
      )
    ] });
  }
  function ProgressRing({ value, size = 44, stroke = 3, children, className }) {
    const r = (size - stroke) / 2;
    const c = 2 * Math.PI * r;
    const ind = value === void 0;
    const off = ind ? c * 0.7 : c * (1 - Math.min(1, Math.max(0, value)));
    return /* @__PURE__ */ (0, import_jsx_runtime39.jsxs)(
      "span",
      {
        className: cx("art-ring", className),
        "data-indeterminate": ind || void 0,
        role: "progressbar",
        "aria-valuemin": 0,
        "aria-valuemax": 100,
        "aria-valuenow": ind ? void 0 : Math.round((value ?? 0) * 100),
        style: { width: size, height: size },
        children: [
          /* @__PURE__ */ (0, import_jsx_runtime39.jsxs)("svg", { width: size, height: size, viewBox: `0 0 ${size} ${size}`, "aria-hidden": "true", children: [
            /* @__PURE__ */ (0, import_jsx_runtime39.jsx)("circle", { cx: size / 2, cy: size / 2, r, strokeWidth: stroke, className: "art-ring__bg" }),
            /* @__PURE__ */ (0, import_jsx_runtime39.jsx)("circle", { cx: size / 2, cy: size / 2, r, strokeWidth: stroke, className: "art-ring__fg", strokeDasharray: c, strokeDashoffset: off })
          ] }),
          /* @__PURE__ */ (0, import_jsx_runtime39.jsx)("span", { className: "art-ring__in", children: children ?? (ind ? null : `${Math.round((value ?? 0) * 100)}`) })
        ]
      }
    );
  }
  return __toCommonJS(index_exports);
})();
window.Direcby=Direcby.__dsMainNs?Object.assign({},Direcby,Direcby.__dsMainNs,{__dsMainNs:undefined}):Direcby;
