import { ReliqLogoIcon } from '@reliq/icons';
import { APPLICATION_NAME, APPLICATION_TAGLINE, APPLICATION_VERSION } from '@reliq/shared';
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '@reliq/ui';
import { Link } from '@tanstack/react-router';

export function AboutPage() {
  return (
    <div className="flex min-h-screen items-center justify-center bg-[rgb(var(--color-background-primary))] p-6">
      <Card className="w-full max-w-lg glass-panel">
        <CardHeader className="items-center text-center">
          <div className="mb-2 flex h-16 w-16 items-center justify-center rounded-[var(--radius-xl)] brand-gradient text-white">
            <ReliqLogoIcon size={32} />
          </div>
          <CardTitle>{APPLICATION_NAME}</CardTitle>
          <CardDescription>{APPLICATION_TAGLINE}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-6">
          <div className="flex justify-center gap-2">
            <Badge>Version {APPLICATION_VERSION}</Badge>
            <Badge>Phase 0</Badge>
          </div>
          <p className="text-center text-[length:var(--font-size-sm)] leading-[var(--line-height-relaxed)] text-[rgb(var(--color-foreground-secondary))]">
            RELIQ is an AI-native engineering platform for IBM Mainframe ecosystems including COBOL,
            JCL, CICS, VSAM, DB2, IMS, and PL/I.
          </p>
          <Link to="/ide">
            <Button className="w-full">Return to IDE</Button>
          </Link>
        </CardContent>
      </Card>
    </div>
  );
}
