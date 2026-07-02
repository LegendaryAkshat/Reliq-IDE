import { useEffect, useState } from "react";

import { useNavigate } from "react-router-dom";

import { waitForBackend } from "@/api/client";

import { ReliqLogo } from "@reliq/icons";



export function SplashScreen() {

  const navigate = useNavigate();

  const [status, setStatus] = useState("Initializing Reliq…");

  const [progress, setProgress] = useState(0);



  useEffect(() => {

    let cancelled = false;

    const timer = setInterval(() => {

      setProgress((p) => Math.min(p + 8, 90));

    }, 200);



    (async () => {

      const ok = await waitForBackend(25, 400);

      if (cancelled) return;

      setProgress(100);

      setStatus(ok ? "Backend ready" : "Starting offline mode");

      await new Promise((r) => setTimeout(r, 700));

      if (!cancelled) navigate("/welcome", { replace: true });

    })();



    return () => {

      cancelled = true;

      clearInterval(timer);

    };

  }, [navigate]);



  return (

    <div className="flex h-full flex-col items-center justify-center gap-10 bg-surface-canvas animate-fade-in">

      <div className="relative animate-slide-up">

        <div className="absolute -inset-8 rounded-full bg-white/[0.03] blur-2xl" />

        <div className="relative flex h-24 w-24 items-center justify-center rounded-2xl bg-white/[0.06] ring-1 ring-white/10">

          <ReliqLogo size={48} />

        </div>

        <div className="absolute -inset-3 rounded-3xl border border-white/10 animate-pulse-soft" />

      </div>

      <div className="text-center animate-slide-up">

        <h1 className="text-2xl font-semibold tracking-tight text-cx-text">Reliq</h1>

        <p className="mt-2 text-sm text-cx-muted">AI-native mainframe intelligence</p>

      </div>

      <div className="w-48 animate-fade-in">

        <div className="h-1 overflow-hidden rounded-full bg-white/5">

          <div

            className="h-full rounded-full bg-white/40 transition-all duration-300 ease-out"

            style={{ width: `${progress}%` }}

          />

        </div>

        <p className="mt-3 text-center text-xs text-cx-muted animate-pulse-soft">{status}</p>

      </div>

    </div>

  );

}

