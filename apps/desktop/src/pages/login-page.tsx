import { ReliqLogoIcon } from '@reliq/icons';
import { APPLICATION_NAME, APPLICATION_TAGLINE } from '@reliq/shared';
import { Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '@reliq/ui';
import { Link } from '@tanstack/react-router';
import { motion } from 'framer-motion';

export function LoginPage() {
  return (
    <div className="flex min-h-screen items-center justify-center bg-[rgb(var(--color-background-primary))] p-6">
      <motion.div
        initial={{ opacity: 0, y: 16 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4 }}
        className="w-full max-w-md"
      >
        <Card className="glass-panel overflow-hidden">
          <CardHeader className="items-center text-center">
            <div className="mb-2 flex h-14 w-14 items-center justify-center rounded-[var(--radius-lg)] brand-gradient text-white">
              <ReliqLogoIcon size={28} />
            </div>
            <CardTitle>{APPLICATION_NAME}</CardTitle>
            <CardDescription>{APPLICATION_TAGLINE}</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="space-y-2">
              <label
                htmlFor="email"
                className="text-[length:var(--font-size-sm)] font-medium text-[rgb(var(--color-foreground-secondary))]"
              >
                Email
              </label>
              <input
                id="email"
                type="email"
                placeholder="engineer@enterprise.com"
                className="h-10 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-tertiary))] px-3 text-[length:var(--font-size-sm)] outline-none focus:border-[rgb(var(--color-border-focus))] focus:ring-2 focus:ring-[rgb(var(--color-border-focus))]/30"
              />
            </div>
            <div className="space-y-2">
              <label
                htmlFor="password"
                className="text-[length:var(--font-size-sm)] font-medium text-[rgb(var(--color-foreground-secondary))]"
              >
                Password
              </label>
              <input
                id="password"
                type="password"
                placeholder="Enter your password"
                className="h-10 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-tertiary))] px-3 text-[length:var(--font-size-sm)] outline-none focus:border-[rgb(var(--color-border-focus))] focus:ring-2 focus:ring-[rgb(var(--color-border-focus))]/30"
              />
            </div>
            <Link to="/workspace">
              <Button className="w-full" size="lg">
                Sign In
              </Button>
            </Link>
            <p className="text-center text-[length:var(--font-size-xs)] text-[rgb(var(--color-foreground-muted))]">
              Authentication will be enabled in a future release.
            </p>
          </CardContent>
        </Card>
      </motion.div>
    </div>
  );
}
