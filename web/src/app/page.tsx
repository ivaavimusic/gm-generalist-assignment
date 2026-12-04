import { AnalysisProvider, PlotDraw, PlotProvider } from "@/components/draw";
import { BaseMap, MapProvider } from "@/components/map";

export default function Home() {
  return (
    <div className="frame h-svh">
      <main className="panel map-panel">
        <h1 className="sr-only">Thonglor and Ekkamai, Bangkok</h1>
        <MapProvider>
          <PlotProvider>
            <AnalysisProvider>
              <BaseMap />
              <div className="map-overlay">
                <PlotDraw />
              </div>
            </AnalysisProvider>
          </PlotProvider>
        </MapProvider>
      </main>
    </div>
  );
}
