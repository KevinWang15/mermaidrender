// Appended to the offline Mermaid distribution by build.rs. Use the built-in
// font metrics and emit actual colors for SVG renderers without CSS variables.
mermaid.initialize({
  startOnLoad: false,
  securityLevel: "strict",
  deterministic: true,
  output: { cssVariables: false, dataAst: false },
});

globalThis.renderDiagram = async (source, theme) => {
  const options = { config: { theme } };
  // prepare resolves front matter and directives. render reuses the parsed model.
  const { config } = await mermaid.prepare(source, options);
  const { svg } = await mermaid.render("diagram", source, options);
  return { svg, theme: config.theme };
};
