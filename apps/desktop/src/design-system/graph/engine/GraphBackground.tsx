export function GraphBackground() {
  return (
    <div className="graph-background pointer-events-none absolute inset-0 overflow-hidden">
      <div className="graph-background-dots absolute inset-0" />
      <div className="graph-background-vignette absolute inset-0" />
    </div>
  );
}
