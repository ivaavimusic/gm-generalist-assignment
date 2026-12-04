import { AnalysisProvider, PlotProvider, PlotWorkspace } from "@/components/draw";
import { DesignScene, DesignsPanel, DesignsProvider } from "@/components/designs";
import { BaseMap, MapProvider, ViewToggle } from "@/components/map";
import { RulesPanel, ViewProvider } from "@/components/rules";

export default function Home() {
  return (
    <div className="frame h-svh">
      <main className="panel map-panel">
        <h1 className="sr-only">Thonglor and Ekkamai, Bangkok</h1>
        <MapProvider>
          <PlotProvider>
            <AnalysisProvider>
              <ViewProvider>
                <DesignsProvider>
                  <BaseMap />
                  <ViewToggle />
                  <DesignScene />
                  <PlotWorkspace>
                    <RulesPanel />
                    <DesignsPanel />
                  </PlotWorkspace>
                </DesignsProvider>
              </ViewProvider>
            </AnalysisProvider>
          </PlotProvider>
        </MapProvider>
      </main>
    </div>
  );
}
