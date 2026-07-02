import { AnimatePresence, motion } from 'framer-motion';
import { useEffect, useState } from 'react';

import { ReliqLogo } from '@reliq/icons';
import { waitForBackendDetailed } from '@/api/client';
import { SplashInitializingOverlay } from '@/features/splash/components/splash-initializing-overlay';
import { SplashLoginPanel } from '@/features/splash/components/splash-login-panel';

const MIN_SPLASH_MS = 800;
const MAX_SPLASH_MS = 3000;

export type SplashPhase = 'initializing' | 'login';

interface SplashScreenProps {
  initialPhase?: SplashPhase;
}

export function SplashScreen({ initialPhase = 'initializing' }: SplashScreenProps) {
  const [phase, setPhase] = useState<SplashPhase>(initialPhase);
  const [elapsedSeconds, setElapsedSeconds] = useState(0);

  useEffect(() => {
    if (phase !== 'initializing') {
      return;
    }

    const startTime = Date.now();
    let cancelled = false;

    const tickInterval = window.setInterval(() => {
      const elapsed = (Date.now() - startTime) / 1000;
      setElapsedSeconds(Math.min(5, elapsed));
    }, 50);

    const finishSplash = () => {
      if (cancelled) return;
      if ((window as any).__TAURI_INTERNALS__) {
        import('@tauri-apps/api/core')
          .then(({ invoke }) => invoke('close_splashscreen'))
          .catch((err) => {
            console.error('Failed to close splashscreen:', err);
            setPhase('login');
          });
      } else {
        setPhase('login');
      }
    };

    void (async () => {
      const backendPromise = waitForBackendDetailed(30, 200);
      const minDelayPromise = new Promise((r) => setTimeout(r, MIN_SPLASH_MS));
      const maxDelayPromise = new Promise((r) => setTimeout(r, MAX_SPLASH_MS));

      await Promise.race([
        Promise.all([backendPromise, minDelayPromise]),
        maxDelayPromise,
      ]);

      finishSplash();
    })();

    return () => {
      cancelled = true;
      window.clearInterval(tickInterval);
    };
  }, [phase]);

  // Cybernetic Grid background styles
  const gridStyle = {
    backgroundImage: `
      linear-gradient(rgba(197, 160, 89, 0.02) 1px, transparent 1px),
      linear-gradient(90deg, rgba(197, 160, 89, 0.02) 1px, transparent 1px)
    `,
    backgroundSize: '40px 40px',
    backgroundPosition: 'center',
  };

  return (
    <div className="relative h-screen w-full overflow-hidden bg-[#020203] font-[family-name:var(--font-family-sans)] text-white select-none">
      {/* Background Gradients & Grid */}
      <div className="absolute inset-0 bg-[radial-gradient(circle_at_center,_rgba(12,12,14,0.85)_0%,_rgba(2,2,3,1)_100%)]" />
      <div className="absolute inset-0 opacity-80" style={gridStyle} />

      {/* Cybernetic Tech Details / Corner Decals */}
      <div className="absolute top-6 left-6 font-mono text-[9px] text-[#c5a059]/40 tracking-wider">
        SYS.LOC: //MAIN/CORE/RELIQ
      </div>
      <div className="absolute top-6 right-6 font-mono text-[9px] text-[#c5a059]/40 tracking-wider">
        STATUS: {phase === 'initializing' ? 'INITIALIZING_CORE' : 'READY_PORTAL'}
      </div>

      {/* Futuristic Scanline Effect */}
      <div className="pointer-events-none absolute inset-0 bg-[linear-gradient(rgba(18,16,16,0)_50%,_rgba(0,0,0,0.15)_50%)] bg-[length:100%_4px] opacity-20" />

      {/* Ambient Floor Glow */}
      <div className="absolute bottom-0 inset-x-0 h-44 bg-[radial-gradient(ellipse_at_bottom,_rgba(212,175,55,0.06)_0%,_transparent_70%)]" />

      {/* LEFT COLUMN: Mainframe CPU Cabinet */}
      <div className="hidden lg:block absolute left-10 xl:left-16 top-[12%] bottom-[15%] w-60 z-10">
        <motion.div
          animate={{
            opacity: phase === 'login' ? 0.2 : 1,
            filter: phase === 'login' ? 'blur(1px)' : 'blur(0px)',
            x: phase === 'login' ? -20 : 0,
          }}
          transition={{ duration: 0.8, ease: [0.16, 1, 0.3, 1] }}
          className="h-full flex items-center"
        >
          <CpuCabinet />
        </motion.div>
      </div>

      {/* RIGHT COLUMN: COBOL & Flowchart Card */}
      <div className="hidden lg:block absolute right-10 xl:right-16 top-[12%] bottom-[15%] w-96 z-10">
        <motion.div
          animate={{
            opacity: phase === 'login' ? 0.2 : 1,
            filter: phase === 'login' ? 'blur(1px)' : 'blur(0px)',
            x: phase === 'login' ? 20 : 0,
          }}
          transition={{ duration: 0.8, ease: [0.16, 1, 0.3, 1] }}
          className="h-full flex items-center justify-end"
        >
          <CobolConsoleCard />
        </motion.div>
      </div>

      {/* CENTER COLUMN: Branding (Logo & Typo) */}
      <motion.div
        animate={{
          opacity: phase === 'login' ? 0 : 1,
          scale: phase === 'login' ? 0.95 : 1,
        }}
        transition={{ duration: 0.6, ease: [0.16, 1, 0.3, 1] }}
        className="absolute inset-0 flex flex-col items-center justify-center pointer-events-none z-10"
      >
        <div className="flex flex-col items-center">
          {/* Compass Logo Container */}
          <div className="relative mb-6 flex h-40 w-40 items-center justify-center">
            {/* Outer Compass Dial Details */}
            <motion.div
              animate={{ rotate: 360 }}
              transition={{ duration: 40, repeat: Infinity, ease: 'linear' }}
              className="absolute h-36 w-36 rounded-full border border-[#c5a059]/30 flex items-center justify-center"
            >
              {/* Compass tick marks */}
              <div className="absolute inset-0 border-t border-b border-[#c5a059]/20" />
              <div className="absolute inset-0 border-l border-r border-[#c5a059]/20" />
            </motion.div>

            {/* Inner Ring */}
            <div className="absolute h-28 w-28 rounded-full border-2 border-[#c5a059]/50 shadow-[0_0_20px_rgba(212,175,55,0.08)] bg-black/60" />

            {/* Pulsing Light Effect for initialization */}
            {phase === 'initializing' && (
              <motion.div
                animate={{ scale: [1, 1.12, 1], opacity: [0.2, 0.05, 0.2] }}
                transition={{ duration: 2.5, repeat: Infinity, ease: 'easeInOut' }}
                className="absolute h-28 w-28 rounded-full bg-[#d4af37]/5"
              />
            )}

            {/* Logo Image */}
            <div className="relative z-10 flex h-14 w-14 items-center justify-center">
              <motion.div
                animate={phase === 'initializing' ? { scale: [0.96, 1.04, 0.96] } : { scale: 1 }}
                transition={{ duration: 2, repeat: Infinity, ease: 'easeInOut' }}
              >
                <ReliqLogo size={64} />
              </motion.div>
            </div>
          </div>

          {/* Typography */}
          <div className="text-center">
            <h1 className="text-[#f5e6c0] text-5xl font-extrabold tracking-[0.45em] pl-[0.45em] drop-shadow-[0_2px_12px_rgba(212,175,55,0.15)]">
              Reliq
            </h1>
            <p className="mt-3 font-mono text-[10px] tracking-[0.4em] text-[#c5a059]/80 pl-[0.4em] uppercase">
              AI-Native Mainframe IDE
            </p>
            <div className="w-10 h-[1px] bg-[#c5a059]/40 mx-auto my-4" />
            <p className="font-sans text-[11px] font-light tracking-wide text-zinc-400">
              Understand legacy. Build the future.
            </p>
          </div>
        </div>
      </motion.div>

      {/* OVERLAYS: Loading state bottom bars or Login screen */}
      <AnimatePresence>
        {phase === 'initializing' && (
          <motion.div
            key="initializing-overlay"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.5 }}
            className="absolute inset-x-12 bottom-8 z-20 flex items-end justify-between"
          >
            {/* Bottom Left: Secure Connection */}
            <SecureConnectionInfo />

            {/* Bottom Center: Initializing workspace and dots */}
            <SplashInitializingOverlay elapsedSeconds={elapsedSeconds} />

            {/* Bottom Right: Tagline info */}
            <BrandTagline />
          </motion.div>
        )}
      </AnimatePresence>

      <AnimatePresence>
        {phase === 'login' && (
          <motion.div
            key="login-panel"
            initial={{ opacity: 0, y: 40 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, ease: [0.16, 1, 0.3, 1], delay: 0.1 }}
            className="absolute inset-0 z-20 flex items-center justify-center px-6"
          >
            <SplashLoginPanel />
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

/* Local UI Components */

function CpuCabinet() {
  return (
    <div className="relative h-[480px] w-60 bg-gradient-to-b from-[#141416] to-[#050506] rounded-xl border border-[#c5a059]/15 shadow-[0_30px_60px_rgba(0,0,0,0.85),_inset_0_1px_1px_rgba(255,255,255,0.03)] overflow-hidden">
      {/* 3D shadow side */}
      <div className="absolute top-0 bottom-0 left-0 w-8 bg-black/50 border-r border-black/40" />

      {/* Center divide line */}
      <div className="absolute top-0 bottom-0 left-[119px] w-[1px] bg-gradient-to-b from-[#c5a059]/10 via-[#c5a059]/20 to-[#c5a059]/10" />

      {/* Mainframe LED strip */}
      <div className="absolute top-16 bottom-16 left-[115px] w-2.5 bg-[#030304] border border-[#c5a059]/10 rounded-full flex flex-col justify-between py-6 items-center">
        <div className="w-[2px] h-14 bg-[#d4af37] rounded-full animate-pulse shadow-[0_0_8px_#d4af37]" />
        <div className="w-[2px] h-8 bg-[#d4af37]/50 rounded-full animate-[pulse_1.8s_infinite] shadow-[0_0_4px_#d4af37]" />
        <div className="w-[2px] h-20 bg-[#d4af37] rounded-full animate-[pulse_2.4s_infinite] shadow-[0_0_10px_#d4af37]" />
        <div className="w-[2px] h-10 bg-[#d4af37]/30 rounded-full animate-[pulse_1.5s_infinite] shadow-[0_0_4px_#d4af37]" />
      </div>

      {/* Muted decorative dots */}
      <div className="absolute top-6 left-12 right-6 h-4 flex gap-1.5 items-center">
        <span className="w-1 h-1 rounded-full bg-emerald-500/80 animate-ping" />
        <span className="w-1 h-1 rounded-full bg-emerald-500/80" />
        <span className="w-1 h-1 rounded-full bg-[#d4af37]/60 animate-pulse" />
        <div className="ml-auto font-mono text-[7px] text-zinc-600 tracking-wider">SYS.OK</div>
      </div>

      {/* System specifications display */}
      <div className="absolute bottom-6 left-12 right-6 font-mono text-[7.5px] text-[#c5a059]/35 leading-normal space-y-1.5 border-t border-[#c5a059]/5 pt-3">
        <div className="flex justify-between"><span>LPAR:</span> <span className="text-zinc-500">PRD_CORE</span></div>
        <div className="flex justify-between"><span>SYS UTIL:</span> <span className="text-zinc-500">14.8%</span></div>
        <div className="flex justify-between"><span>TEMP:</span> <span className="text-zinc-500">32°C</span></div>
      </div>
    </div>
  );
}

function CobolConsoleCard() {
  return (
    <div className="relative h-[480px] w-96 bg-black/65 backdrop-blur-lg rounded-2xl border border-[#c5a059]/25 p-5 shadow-[0_24px_64px_rgba(0,0,0,0.7)] flex flex-col justify-between overflow-hidden">
      {/* COBOL Code Header & Content */}
      <div className="font-mono text-[8.5px] text-[#d4af37]/90 leading-relaxed select-text pointer-events-auto">
        <span className="text-[#c5a059]/50 font-bold">COBOL PROGRAM: CUSTOMER-ENQ</span>
        <br /><br />
        IDENTIFICATION DIVISION.<br />
        PROGRAM-ID. CUSTOMER-ENQ.<br />
        AUTHOR. RELIQ.<br /><br />
        DATA DIVISION.<br />
        WORKING-STORAGE SECTION.<br />
        &nbsp;&nbsp;01 WS-CUSTOMER-ID&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;PIC 9(6).<br />
        &nbsp;&nbsp;01 WS-STATUS&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;PIC X(2).<br />
        &nbsp;&nbsp;01 WS-RESPONSE&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;PIC X(80).<br /><br />
        PROCEDURE DIVISION.<br />
        &nbsp;&nbsp;PERFORM INITIALIZE.<br />
        &nbsp;&nbsp;PERFORM VALIDATE-CUSTOMER.<br />
        &nbsp;&nbsp;IF WS-STATUS = &apos;OK&apos;<br />
        &nbsp;&nbsp;&nbsp;&nbsp;PERFORM FETCH-DETAILS.<br />
        &nbsp;&nbsp;ELSE<br />
        &nbsp;&nbsp;&nbsp;&nbsp;PERFORM RETURN-ERROR.<br />
        &nbsp;&nbsp;END-IF.<br />
        &nbsp;&nbsp;STOP RUN.
      </div>

      {/* SVG Flowchart */}
      <div className="w-full h-[220px] mt-2 relative border-t border-[#c5a059]/10 pt-2 flex items-center justify-center">
        <svg width="100%" height="100%" viewBox="0 0 300 220" className="overflow-visible select-none">
          <defs>
            <marker id="arrow" viewBox="0 0 10 10" refX="6" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
              <path d="M 0 1.5 L 7 5 L 0 8.5 z" fill="#c5a059" />
            </marker>
          </defs>

          {/* Flowchart Nodes */}
          {/* MAIN */}
          <rect x={120} y={10} width={60} height={20} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={150} y={20} fontFamily="monospace" fontSize="8" fill="#c5a059" textAnchor="middle" dominantBaseline="central">MAIN</text>

          {/* INITIALIZE */}
          <rect x={35} y={65} width={80} height={22} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={75} y={76} fontFamily="monospace" fontSize="8" fill="#c5a059" textAnchor="middle" dominantBaseline="central">INITIALIZE</text>

          {/* VALIDATE-CUSTOMER */}
          <rect x={185} y={65} width={100} height={22} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={235} y={76} fontFamily="monospace" fontSize="8" fill="#c5a059" textAnchor="middle" dominantBaseline="central">VALIDATE-CUSTOMER</text>

          {/* FETCH-DETAILS */}
          <rect x={35} y={120} width={80} height={22} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={75} y={131} fontFamily="monospace" fontSize="7" fill="#c5a059" textAnchor="middle" dominantBaseline="central">FETCH-DETAILS</text>

          {/* RETURN-ERROR */}
          <rect x={195} y={120} width={80} height={22} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={235} y={131} fontFamily="monospace" fontSize="7" fill="#c5a059" textAnchor="middle" dominantBaseline="central">RETURN-ERROR</text>

          {/* END */}
          <rect x={130} y={180} width={40} height={20} rx={4} fill="black" stroke="#c5a059" strokeWidth="1" />
          <text x={150} y={190} fontFamily="monospace" fontSize="8" fill="#c5a059" textAnchor="middle" dominantBaseline="central">END</text>

          {/* Connections */}
          {/* Main Stem */}
          <path d="M 150 30 L 150 48" stroke="#c5a059" strokeWidth="1" fill="none" />
          {/* Left Branch */}
          <path d="M 150 48 L 75 48 L 75 65" stroke="#c5a059" strokeWidth="1" fill="none" markerEnd="url(#arrow)" />
          {/* Right Branch */}
          <path d="M 150 48 L 235 48 L 235 65" stroke="#c5a059" strokeWidth="1" fill="none" markerEnd="url(#arrow)" />
          {/* Initialize to Fetch */}
          <path d="M 75 87 L 75 120" stroke="#c5a059" strokeWidth="1" fill="none" markerEnd="url(#arrow)" />
          {/* Validate to Error */}
          <path d="M 235 87 L 235 120" stroke="#c5a059" strokeWidth="1" fill="none" markerEnd="url(#arrow)" />
          {/* Fetch to End */}
          <path d="M 75 142 L 75 162 L 150 162 L 150 180" stroke="#c5a059" strokeWidth="1" fill="none" markerEnd="url(#arrow)" />
          {/* Error to End */}
          <path d="M 235 142 L 235 162 L 150 162" stroke="#c5a059" strokeWidth="1" fill="none" />
        </svg>
      </div>

      {/* Code indicator icon in bottom-left */}
      <div className="absolute bottom-3.5 left-3.5 font-mono text-[8px] text-[#c5a059]/65 font-bold tracking-widest bg-black/40 px-1.5 py-0.5 rounded border border-[#c5a059]/10">
        &lt;/&gt;
      </div>
    </div>
  );
}

function SecureConnectionInfo() {
  return (
    <div className="flex items-center gap-3">
      <div className="flex h-10 w-10 items-center justify-center rounded-lg border border-[#c5a059]/20 bg-black/45 shadow-[0_0_12px_rgba(212,175,55,0.05)]">
        <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#d4af37" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
          <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
          <path d="M12 11V7" strokeWidth="2.5" />
          <circle cx="12" cy="14" r="1.5" fill="#d4af37" />
        </svg>
      </div>
      <div className="font-mono text-left select-none">
        <div className="text-[9px] font-bold tracking-[0.1em] text-[#f5e6c0]">SECURE CONNECTION</div>
        <div className="text-[8px] text-[#c5a059]/50 tracking-wider">Z/OS (LPAR1)</div>
      </div>
    </div>
  );
}

function BrandTagline() {
  return (
    <div className="border-l border-[#c5a059]/20 pl-4 font-mono text-left select-none">
      <div className="text-[9px] font-bold tracking-[0.1em] text-[#f5e6c0]">BUILT FOR ENGINEERS.</div>
      <div className="text-[8px] text-[#c5a059]/50 tracking-wider">POWERED BY INTELLIGENCE.</div>
    </div>
  );
}
