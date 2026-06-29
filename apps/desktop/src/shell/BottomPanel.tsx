import { cn } from "@/lib/utils";



interface BottomPanelTabsProps {

  tabs: { id: string; label: string }[];

  active: string;

  onChange: (id: string) => void;

  children: React.ReactNode;

}



export function BottomPanelTabs({ tabs, active, onChange, children }: BottomPanelTabsProps) {

  return (

    <div className="flex h-full flex-col">

      <div className="flex border-b border-white/[0.06] bg-surface-raised/50 px-1">

        {tabs.map((t) => (

          <button

            key={t.id}

            type="button"

            onClick={() => onChange(t.id)}

            className={cn(

              "relative px-4 py-2.5 text-xs font-medium transition-colors",

              active === t.id ? "text-cx-text" : "text-cx-muted hover:text-cx-text",

            )}

          >

            {t.label}

            {active === t.id && (

              <span className="absolute inset-x-2 bottom-0 h-0.5 rounded-full bg-white/50" />

            )}

          </button>

        ))}

      </div>

      <div className="flex-1 overflow-auto p-4 text-sm">{children}</div>

    </div>

  );

}


