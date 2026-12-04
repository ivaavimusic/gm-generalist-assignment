import { Button } from "@/components/ui/button";

export default function Home() {
  return (
    <div className="frame">
      <main className="panel flex flex-1 flex-col justify-between">
        <span className="mono text-muted-foreground">General Machines</span>
        <h1 className="serif text-4xl sm:text-6xl">Blank, ready to build.</h1>
        <div>
          <Button>Start</Button>
        </div>
      </main>
    </div>
  );
}
