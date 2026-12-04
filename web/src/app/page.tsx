import { AnalysisProvider, PlotProvider, PlotWorkspace } from "@/components/draw";
import { BaseMap, MapProvider, ViewToggle } from "@/components/map";
import { PlotEnvelope, RulesPanel, ViewProvider } from "@/components/rules";

export default function Home() {
  return (
    <div className="frame h-svh">
      <main className="panel map-panel">
        <h1 className="sr-only">Thonglor and Ekkamai, Bangkok</h1>
        <MapProvider>
          <PlotProvider>
            <AnalysisProvider>
              <ViewProvider>
                <BaseMap />
                <ViewToggle />
                <PlotEnvelope />
                <PlotWorkspace>
                  <RulesPanel />
                </PlotWorkspace>
              </ViewProvider>
            </AnalysisProvider>
          </PlotProvider>
        </MapProvider>
      </main>
    </div>
  );
}
