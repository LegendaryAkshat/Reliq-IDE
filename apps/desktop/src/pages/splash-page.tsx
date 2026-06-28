import { ReliqLogoIcon } from '@reliq/icons';
import { APPLICATION_NAME, APPLICATION_TAGLINE } from '@reliq/shared';
import { motion } from 'framer-motion';
import { useEffect } from 'react';
import { useNavigate } from '@tanstack/react-router';

export function SplashPage() {
  const navigate = useNavigate();

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void navigate({ to: '/login' });
    }, 2400);

    return () => window.clearTimeout(timer);
  }, [navigate]);

  return (
    <div className="relative flex h-full min-h-screen items-center justify-center overflow-hidden bg-[rgb(var(--color-background-primary))]">
      <div className="absolute inset-0 brand-gradient opacity-10" />
      <div className="absolute -left-24 top-1/4 h-72 w-72 rounded-full bg-[rgb(var(--color-brand-secondary))]/20 blur-3xl" />
      <div className="absolute -right-24 bottom-1/4 h-72 w-72 rounded-full bg-[rgb(var(--color-brand-primary))]/20 blur-3xl" />

      <motion.div
        initial={{ opacity: 0, y: 24 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6, ease: [0.4, 0, 0.2, 1] }}
        className="relative z-10 flex flex-col items-center gap-6 text-center"
      >
        <motion.div
          animate={{ scale: [1, 1.05, 1] }}
          transition={{ duration: 2, repeat: Infinity, ease: 'easeInOut' }}
          className="flex h-20 w-20 items-center justify-center rounded-[var(--radius-xl)] brand-gradient text-white shadow-[var(--shadow-xl)]"
        >
          <ReliqLogoIcon size={40} />
        </motion.div>

        <div className="space-y-2">
          <h1 className="text-[length:var(--font-size-4xl)] font-bold tracking-tight text-[rgb(var(--color-foreground-primary))]">
            {APPLICATION_NAME}
          </h1>
          <p className="text-[length:var(--font-size-lg)] text-[rgb(var(--color-foreground-secondary))]">
            {APPLICATION_TAGLINE}
          </p>
        </div>

        <motion.div
          initial={{ width: 0 }}
          animate={{ width: 160 }}
          transition={{ duration: 2, ease: 'easeInOut' }}
          className="mt-4 h-1 rounded-[var(--radius-full)] brand-gradient"
        />
      </motion.div>
    </div>
  );
}
