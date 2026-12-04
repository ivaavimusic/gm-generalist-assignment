import type { Metadata } from "next";
import Link from "next/link";
import { Separator } from "@/components/ui/separator";

export const metadata: Metadata = { title: "Terms of use" };

const terms = [
  ["Indicative only", "The tool gives a first estimate of what may be built on a plot in Bangkok. It is not a permit, a legal opinion, an architectural design or a survey."],
  ["Not legal or professional advice", "Building and zoning rules change, have exceptions and are interpreted by the authorities. Before buying land, designing or applying for a permit, get a land-use certificate from the Bangkok Metropolitan Administration and advice from a licensed Thai architect or engineer."],
  ["Data may be wrong or out of date", "Map, building and road data come from the Bangkok Metropolitan Administration and other public sources. Some values are estimated, and the tool labels them."],
  ["Rules modelled", "The tool models a stated subset of the Bangkok Comprehensive Plan B.E. 2556 and the national and Bangkok building regulations. Rules it does not model can still apply."],
  ["No warranty", "The tool is provided as is, without warranty of any kind. The authors are not liable for any loss arising from its use."],
  ["Your inputs", "Plots you draw stay in your browser. The tool does not ask for personal data."],
] as const;

export default function Terms() {
  return (
    <div className="frame">
      <main className="panel flex flex-1 flex-col gap-8">
        <Link href="/" className="mono text-muted-foreground">Back</Link>
        <h1 className="serif text-4xl sm:text-5xl">Terms of use</h1>
        <ol className="flex max-w-2xl flex-col gap-6">
          {terms.map(([title, body], i) => (
            <li key={title} className="flex flex-col gap-1">
              <span className="mono text-muted-foreground">{String(i + 1).padStart(2, "0")} {title}</span>
              <p className="text-foreground/80">{body}</p>
            </li>
          ))}
        </ol>
        <Separator />
        <div className="flex max-w-2xl flex-col gap-2">
          <span className="mono text-muted-foreground">Data</span>
          <p className="text-foreground/80">
            Zoning, road and building data · Bangkok Metropolitan Administration, Department of City Planning and Urban Development. Used with attribution for one demo area, without personal data. The BMA states no licence, and all rights in the data remain with the BMA. To request removal, open an issue on the project repository.
          </p>
        </div>
      </main>
    </div>
  );
}
