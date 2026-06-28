import { IdeShellLayout } from '@/layouts/ide-shell-layout';
import { EditorPanel } from '@/features/editor/components/editor-panel';
import { ExplorerPanel } from '@/features/explorer/components/explorer-panel';
import { TerminalPanel } from '@/features/terminal/components/terminal-panel';

export function IdePage() {
  return (
    <IdeShellLayout
      explorer={<ExplorerPanel />}
      editor={<EditorPanel />}
      terminal={<TerminalPanel />}
    />
  );
}
