import { cn } from "@/lib/utils";



interface BottomPanelTabsProps {

  tabs: { id: string; label: string }[];

  active: string;

  onChange: (id: string) => void;

  children: React.ReactNode;

}



export function BottomPanelTabs({ tabs, active, onChange, children }: BottomPanelTabsProps) {

  return (

    <div className="flex h-full min-h-0 flex-col">

      <div className="flex shrink-0 border-b border-overlay bg-surface-raised/80 px-1 backdrop-blur-sm">

        {tabs.map((t) => (

          <button

            key={t.id}

            type="button"

            onClick={() => onChange(t.id)}

            className={cn(

              "relative px-4 py-2.5 text-xs font-medium transition-colors",

              active === t.id
                ? "text-interactive"
                : "text-cx-muted hover:bg-overlay-subtle hover:text-cx-text",

            )}

          >

            {t.label}

            {active === t.id && (

              <span className="absolute inset-x-2 bottom-0 h-0.5 rounded-full bg-interactive" />

            )}

          </button>

        ))}

      </div>

      <div className="min-h-0 flex-1 overflow-y-auto p-4 pb-3 text-sm">{children}</div>

    </div>

  );

}


