import { motion } from 'framer-motion';

interface SplashInitializingOverlayProps {
  elapsedSeconds: number;
}

export function SplashInitializingOverlay({ elapsedSeconds }: SplashInitializingOverlayProps) {
  const duration = 5;
  const totalDots = 8;
  const activeDotCount = (elapsedSeconds / duration) * totalDots;

  return (
    <div className="flex flex-col items-center gap-2.5 select-none">
      <p className="font-mono text-[9px] font-bold tracking-[0.25em] text-[#f5e6c0] uppercase">
        Initializing Workspace
      </p>
      
      {/* 8 Dots loading indicator */}
      <div className="flex items-center justify-center gap-2 h-3">
        {Array.from({ length: totalDots }, (_, index) => {
          const diff = activeDotCount - index;
          let opacity = 0.15; // Muted by default
          let scale = 0.85;

          if (diff >= 1) {
            opacity = 1.0;
            scale = 1.0;
          } else if (diff > 0) {
            opacity = 0.15 + diff * 0.85;
            scale = 0.85 + diff * 0.15;
          }

          return (
            <motion.span
              key={index}
              animate={{ opacity, scale }}
              transition={{ duration: 0.1 }}
              className="h-2.5 w-2.5 rounded-full bg-[#d4af37] shadow-[0_0_6px_rgba(212,175,55,0.75)]"
            />
          );
        })}
      </div>
    </div>
  );
}
