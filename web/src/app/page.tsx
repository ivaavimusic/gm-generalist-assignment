import Link from "next/link";
import { AnalysisProvider, PlotProvider, PlotWorkspace } from "@/components/draw";
import { DesignScene, DesignsPanel, DesignsProvider } from "@/components/designs";
import { BrandMark } from "@/components/brand";
import { ShareMenu } from "@/components/share";
import { BaseMap, ControlsDialog, MapHints, MapProvider, ViewToggle, ZoneTint } from "@/components/map";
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
                  <BrandMark className="brand-mark" />
                  <ViewToggle />
                  <ShareMenu />
                  <ZoneTint />
                  <ControlsDialog />
                  <DesignScene />
                  <div className="map-foot">
                    <p className="map-note">
                      Indicative only, <Link href="/terms">read the terms</Link>
                    </p>
                    <MapHints />
                  </div>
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
