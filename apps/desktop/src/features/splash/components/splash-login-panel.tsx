import { ReliqLogo } from '@reliq/icons';
import { Button } from '@reliq/ui';
import { useNavigate } from '@tanstack/react-router';
import { motion } from 'framer-motion';

export function SplashLoginPanel() {
  const navigate = useNavigate();

  return (
    <motion.div
      initial={{ opacity: 0, y: 20, scale: 0.98 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      transition={{ duration: 0.5, ease: [0.4, 0, 0.2, 1] }}
      className="w-full max-w-md rounded-[var(--radius-lg)] border border-[#c5a059]/40 bg-black/75 p-8 shadow-[0_24px_64px_rgba(0,0,0,0.6)] backdrop-blur-xl"
    >
      <div className="mb-6 text-center flex flex-col items-center">
        {/* Small Compass Logo */}
        <div className="relative mb-3 flex h-16 w-16 items-center justify-center">
          <div className="absolute h-14 w-14 rounded-full border border-[#c5a059]/30 flex items-center justify-center">
            <div className="absolute h-10 w-10 rounded-full border border-[#c5a059]/50 bg-black/60" />
          </div>
          <div className="relative z-10">
            <ReliqLogo size={32} />
          </div>
        </div>

        <h1 className="text-[#f5e6c0] text-2xl font-extrabold tracking-[0.3em] pl-[0.3em] mb-1">
          RELIQ
        </h1>
        <div className="w-6 h-[1px] bg-[#c5a059]/30 my-2" />

        <h2 className="text-[length:var(--font-size-md)] font-semibold tracking-[0.2em] text-[#d4af37] uppercase">
          Sign In
        </h2>
        <p className="mt-1 text-[length:var(--font-size-xs)] text-white/50">
          Access your mainframe engineering workspace
        </p>
      </div>

      <div className="space-y-4">
        <div className="space-y-2">
          <label htmlFor="splash-email" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90">
            Email
          </label>
          <input
            id="splash-email"
            type="email"
            placeholder="engineer@enterprise.com"
            className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
          />
        </div>
        <div className="space-y-2">
          <label htmlFor="splash-password" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90">
            Password
          </label>
          <input
            id="splash-password"
            type="password"
            placeholder="Enter your password"
            className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
          />
        </div>
        <Button
          className="w-full border border-[#c5a059]/50 bg-[#c5a059]/20 text-[#f5e6c0] hover:bg-[#c5a059]/35"
          size="lg"
          onClick={() => void navigate({ to: '/workspace' })}
        >
          Sign In
        </Button>
        <p className="text-center text-[length:var(--font-size-xs)] text-white/50">
          Authentication will be enabled in a future release.
        </p>
      </div>
    </motion.div>
  );
}
