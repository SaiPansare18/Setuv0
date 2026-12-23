export default function Home() {
  return (
    <div className="flex flex-col flex-1 items-center justify-center bg-canvas font-sans">
      <h1 className="text-3xl font-bold text-ink leading-10 tracking-tight">Setuvo</h1>
      <p className="max-w-md text-lg text-ink-muted leading-8">
        Connect college event organizers with sponsors. Build trust through verified metrics.
      </p>
      <button className="bg-accent hover:bg-accent-hover text-on-accent px-4 py-2 rounded-md transition-colors mt-4">Get Started</button>
    </div>
  );
}