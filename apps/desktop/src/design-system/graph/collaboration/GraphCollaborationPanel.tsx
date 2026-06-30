import { loadSavedViews, type SavedGraphView } from "./graphViews";

export function GraphCollaborationPanel({
  projectId,
  onLoadView,
}: {
  projectId: string;
  onLoadView: (view: SavedGraphView) => void;
}) {
  const views = loadSavedViews(projectId);
  if (!views.length) return null;
  return (
    <div className="glass-panel absolute bottom-20 left-4 z-20 max-w-xs rounded-xl p-3 text-xs">
      <div className="mb-2 font-semibold text-cx-muted">Saved Views</div>
      {views.slice(0, 5).map((v) => (
        <button
          key={v.id}
          type="button"
          onClick={() => onLoadView(v)}
          className="block w-full truncate rounded px-2 py-1 text-left hover:bg-overlay-subtle"
        >
          {v.name}
        </button>
      ))}
    </div>
  );
}
