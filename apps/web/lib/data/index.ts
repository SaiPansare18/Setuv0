// Single entry point for all screen data. Screens never import mock or api directly.
// Source is chosen by NEXT_PUBLIC_DATA_SOURCE: "mock" (default) or "api".
// "api" is not implemented yet, so it falls back to mock to keep the demo safe.
export * from "./mock";
