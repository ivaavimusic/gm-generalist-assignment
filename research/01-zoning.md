# 01 - Bangkok zoning (land-use zones) research

Researched 2026-12-04. Primary source for all zone numbers: the Royal Gazette text of the Ministerial Regulation (the "Regulation"), Vol. 130, Part 41 Kor, 16 May 2556 (2013), 82 pages, downloaded and text-extracted by me from https://download.asa.or.th/03media/04law/cpa/mr56-bma.pdf (mirror of the Gazette). Thai quotes below are from that text (extraction has odd spaces; I normalised them). Confidence is "high" where read directly from the Regulation.

Thai numerals: ๑=1 ๒=2 ๓=3 ๔=4 ๕=5 ๖=6 ๗=7 ๘=8 ๙=9 ๐=0.

---

## 1. Which plan is in force and where it is published

**In force: ผังเมืองรวมกรุงเทพมหานคร พ.ศ. 2556 (2013), the 3rd revision ("ฉบับปรับปรุงครั้งที่ 3").** Enacted as "กฎกระทรวง ให้ใช้บังคับผังเมืองรวมกรุงเทพมหานคร พ.ศ. ๒๕๕๖", signed 9 May 2556, Gazette 16 May 2556.
- Source: https://download.asa.or.th/03media/04law/cpa/mr56-bma.pdf (page 1, "เล่ม ๑๓๐ ตอนที่ ๔๑ ก ราชกิจจานุเบกษา ๑๖ พฤษภาคม ๒๕๕๖"; last page "ให้ไว้ ณ วันที่ ๙ พฤษภาคม พ.ศ. ๒๕๕๖"). Confidence: high.
- Effective date 16 May 2556: https://mgronline.com/qol/detail/9560000058229 ("จะมีผลบังคับใช้กฎกระทรวง...พ.ศ. 2556 ในวันที่ 16 พ.ค. 2556"). High.
- Third revision: https://asa.or.th/laws/news20130517/ (title "ผังเมืองรวมกรุงเทพมหานคร ฉบับปรับปรุงครั้งที่ 3 คลอดแล้ว"). Medium (title only seen in search result).

**Legal status as of Dec 2026: the 2013 plan is still the operative plan; the 4th revision is NOT yet in force.**
- Regulation clause 1: "กฎกระทรวงนี้ให้ใช้บังคับได้มีกําหนดห้าปี" (valid for five years). So it nominally ran 16 May 2556 to 15 May 2561 (home.co.th, https://www.home.co.th/hometips/topic-18413, says "สิ้นสุดวันที่ 15 พฤษภาคม 2561", high).
- How it stays alive after 2561 is **UNVERIFIED** (I did not find the extension instrument or the section of the City Planning Act 2562 that continues it). Every 2026 news source nevertheless treats it as the current plan: Nation Thailand "Bangkok Comprehensive Plan B.E. 2556 (2013)... outdated" (https://www.nationthailand.com/news/general/40062056); Thansettakij "The 2013 plan remains in effect until the new one is officially announced" (https://thansettakij.com/real-estate/667968). Medium-high on "still applied"; legal mechanism UNVERIFIED.
- 4th revision (draft): Bangkok provincial city-planning committee approved the draft 9 Apr 2026 (search summary of Thai news; medium). 90-day public posting: Thansettakij says 10 Aug - 7 Nov 2026 (https://thansettakij.com/real-estate/667968); another search summary says 10 Aug - 9 Nov 2026; Nation/Wikipedia say posting began June 2026 (conflicting, https://en.wikipedia.org/wiki/Bangkok_Comprehensive_Plan). Expected to take effect mid-2027 to late 2027 (Nation: "around mid-2027"; Thai news: "ปลายปี 2570"). Road-reservation lines cut from 148 to 96. Confidence on dates: low-medium. **Plot rules can change in 2027; the tool must show "2013 plan, in force; 4th revision pending" and date-stamp results.**
- Draft changes (not law): new zone codes such as ย.11-ย.15 / พ.1-พ.8 appear in draft coverage (https://www.thebangkokinsight.com/45400/, medium), and draft ย.9 values are expected to change (the GitHub project below says so).

**Where official documents/maps are published (not all verified reachable):**
- BMA City Planning and Urban Development Department (สำนักการวางผังและพัฒนาเมือง): https://webportal.bangkok.go.th/cpud ; the 2556 plan PDF mirror https://webportal.bangkok.go.th/public/user_files_editor/354/aboutcpud/2556/1/06_cpd56.pdf (appeared in search, I did not open it). Old site cpd.bangkok.go.th (mgronline says the Regulation text was there in 2013).
- Draft 4th revision materials: webportal.bangkok.go.th/cpud and plan4bangkok.com (search summary; medium).
- Gazette PDF (what I used): https://download.asa.or.th/03media/04law/cpa/mr56-bma.pdf
- BMA 3D/colour-plan service named in a third-party repo: ArcGIS service `DOL/LupDolWms`, layer 1 "ผังเมืองรวม 2556", host `3d-cpd.bangkok.go.th` (see section 5). I could not reach it from here.

---

## 2. Zone categories, codes, FAR, OSR (the table)

### Definitions (Regulation clause 4, quoted)
- FAR: "อัตราส่วนพื้นที่อาคารรวมต่อพื้นที่ดิน" = "อัตราส่วนพื้นที่อาคารรวมทุกชั้นของอาคารทุกหลังต่อพื้นที่ดินที่ใช้เป็นที่ตั้งอาคาร" (total floor area of all floors of all buildings / land area on which the buildings sit).
- OSR: "อัตราส่วนของที่ว่างต่อพื้นที่อาคารรวม" = "อัตราส่วนของที่ว่างอันปราศจากสิ่งปกคลุมของพื้นที่ดินที่ใช้เป็นที่ตั้งอาคารต่อพื้นที่อาคารรวมทุกชั้นของอาคารทุกหลัง" (uncovered open space of the land / TOTAL floor area of all floors of all buildings). So **OSR = open space area / total GFA, NOT / plot area.** High.
- Worked consequence (my arithmetic, not from the Regulation): plot 1,000 m2 in ย.9: max GFA = 7,000 m2; min open space = 4.5% x 7,000 = 315 m2 (31.5% of the plot).
- Each OSR clause adds: "แต่อัตราส่วนของที่ว่างต้องไม่ต่ํากว่าเกณฑ์ขั้นต่ําของที่ว่างอันปราศจากสิ่งปกคลุมตามกฎหมายว่าด้วยการควบคุมอาคาร" i.e. the open space must ALSO meet the minimum under the Building Control law; use whichever is stricter. The Building Control Act minimum numbers are **UNVERIFIED** here.
- Tree-planting rule (every zone clause incl. ย.5-ย.10, พ.1-พ.5; 25 of 25 zone clauses contain it): "ให้มีพื้นที่น้ําซึมผ่านได้เพื่อปลูกต้นไม้ไม่น้อยกว่าร้อยละห้าสิบของพื้นที่ว่าง" = at least 50% of the open space must be permeable, for planting trees. High.
- Anti-subdivision rule (each zone): for land already used and later subdivided, the FAR and OSR apply to all resulting plots combined.

### Table (each row read from the Regulation clause shown; all high confidence)

Colour groups per clause 7: ย.1-4 yellow (low-density residential); ย.5-7 orange (medium); ย.8-10 brown (very high density, "หนาแน่นมาก"); พ.1-5 red (commercial); อ.1-3 industrial; ก.1-5 agriculture/rural; ศ.1-2 cultural/institutional; ส. government/utilities.

| Zone | Clause | Colour / type | FAR (max) | OSR (min, of total GFA) | Condo / residential building (อาคารอยู่อาศัยรวม) |
|---|---|---|---|---|---|
| ย.1 | 8 | Yellow, low density | 1 : 1 | 40% | Banned (clause 8(12) bans อาคารอยู่อาศัยรวม); height max 12 m |
| ย.2 | 9 | Yellow | 1.5 : 1 | 20% | Banned except <=1,000 m2 GFA on road >=16 m ROW (9(12)(ค)) |
| ย.3 | 10 | Yellow | 2.5 : 1 | 12.5% | Not extracted - UNVERIFIED |
| ย.4 | 11 | Yellow | 3 : 1 | 10% | Not extracted - UNVERIFIED |
| ย.5 | 12 | Orange, medium | 4 : 1 | 7.5% | Allowed; >10,000 m2 GFA only if road >=30 m or within 500 m of mass-transit station (12(11)) |
| ย.6 | 13 | Orange | 4.5 : 1 | 6.5% | Same >10,000 m2 gate (30 m road or 500 m of station) |
| ย.7 | 14 | Orange | 5 : 1 | 6% | Same >10,000 m2 gate |
| ย.8 | 15 | Brown, very high | 6 : 1 | 5% | Allowed, no size gate on residential found |
| ย.9 | 16 | Brown, in mass-transit service area | 7 : 1 | 4.5% | Allowed, no size gate on residential found |
| ย.10 | 17 | Brown, next to CBD + transit | 8 : 1 | 4% | Allowed, no size gate on residential found |
| พ.1 | 18 | Red, community commercial | 5 : 1 | 6% | Residential building >5,000 m2 GFA gated (18(9)) |
| พ.2 | 19 | Red | 6 : 1 | 5% | Allowed, no residential size gate found |
| พ.3 | 20 | Red | 7 : 1 | 4.5% | Allowed |
| พ.4 | 21 | Red | 8 : 1 | 4% | Allowed |
| พ.5 | 22 | Red, CBD | 10 : 1 | 3% | Allowed |
| อ.1 / อ.2 / อ.3 | 23-25 | Industrial/warehouse | 2 / 1.5 / 1 | 15% / 20% / 40% | not researched |
| ก.1-ก.5 | 26-30 | Agriculture/rural | 0.5 / 1 / 0.5 / 1 / 1 | 100% / 40% / 100% / 40% / 40% | not researched |
| ศ.1 / ศ.2 | 31-32 | Cultural/institutional | 3 / 4 | 10% / 7.5% | not researched |
| ส. | 33 | Government/utilities | not stated as FAR | - | not researched |

Quote examples: ย.9 (clause 16): "มีอัตราส่วนพื้นที่อาคารรวมต่อพื้นที่ดินไม่เกิน ๗ : ๑" and "มีอัตราส่วนของที่ว่างต่อพื้นที่อาคารรวมไม่น้อยกว่าร้อยละสี่จุดห้า". ย.10 (clause 17): "ไม่เกิน ๘ : ๑", "ร้อยละสี่". พ.5 (clause 22): "๑๐ : ๑", "ร้อยละสาม".
Cross-check: ย.8 FAR 6 / OSR 5 matches https://www.tooktee.com/article/?cid=1332 ("ย.8 FAR = 6 และ OSR =5"). ย.9 FAR 7 / OSR 4.5% matches a third-party tool README https://github.com/Danish137/bangkok-zoning-feasibility-3D ("Clause 16: FAR 7, OSR 4.5 %"). Note: older articles that list ย.1-5 FAR 1.0-3.0, ย.6-10 FAR 3.5-5.5, etc. (thebangkokinsight) describe the DRAFT 4th revision, not the law in force; do not use them.

### Notes on use restrictions inside the brown/red zones (clause texts)
- ย.9: hotels >80 rooms banned unless on road >=12 m or within 500 m of mass-transit station; commercial >5,000 m2 (up to 10,000 m2 needs road >=12 m or station); offices >10,000 m2 need road >=16 m or station (16(8)-(10)). Residential/condos have no gate. High.
- ย.7 (added 5 Dec, read in the Gazette text): offices over 1,000 m2 banned, except over 1,000 up to 10,000 m2 on a road >=16 m or within 500 m of a station (14(13)). So no office over 10,000 m2 in ย.7. For comparison ย.5 12(13): over 300 m2 banned except up to 1,000 m2 on >=12 m or station; ย.6 13(13) and ย.8 15(12): over 1,000 m2 banned except up to 2,000 m2 on >=16 m (ย.8 12 m) or station (sub-clause (ข) not read). High for ย.7.
- ย.10: hotel >80 rooms and office >10,000 m2 need road >=12 m or station (17(8),(10)). พ.3: office >5,000 m2 up to 10,000 needs 16 m; >10,000 needs 30 m or station (20(11)).
- "Within 500 m of a station" is measured from the platform boundary (clause 37: "ให้วัดระยะจากแนวเขตชานชาลาสถานีรถไฟฟ้าขนส่งมวลชน").
- The sub-area codes (e.g. ย.9-1 to ย.9-30, ย.10-1 to ย.10-13, ย.8-1 to ย.8-26, ย.7-1 to ย.7-30, ย.5-1 to ย.5-37, ย.6-1 to ย.6-48, พ.3/4/5 sub-areas) are map labels; FAR/OSR are set at the zone-code level (e.g. all of ย.9-1..30 share FAR 7). Source: clause 7.

### Height and setbacks
- The Regulation sets a building height cap only in the low-density zones (the 12 m "วัดจากระดับถนนถึงยอดผนังของชั้นสูงสุด" limit appears in ย.1 and several other low-density/agri clauses; I did not map exactly which). **No height cap for ย.8-ย.10 / พ.2-พ.5 was found in the Regulation.** Real height and setback limits come from the Building Control Act and BMA Building Control Ordinance (e.g. height vs. road width, setback from plot line, aviation limits). These are **UNVERIFIED in this research; track 1+ (building rules) must cover them.** In ย.1 the Regulation requires a gap of at least 2 m around the building (8(3)).

---

## 3. Special FAR rules

### 3a. Road-width gating (clause 36 and the exceptions in each zone)
FAR itself does not drop with narrow roads in the Regulation; instead **road width and distance to stations unlock particular uses/sizes** (offices, hotels, big commercial, big residential). Clause 36 defines what counts as qualifying road frontage (quoted):
- Road with ROW >= 10 m: plot must have a side >= 12 m on a public road of ROW >= 10 m, continuous to another public road (one side >= 10 m, other >= 8 m), and plot within 200 m of that junction.
- >= 12 m: plot side >= 12 m on a >= 12 m road, linking to roads of >= 12 m and >= 8 m, within 200 m.
- >= 16 m: plot side >= 16 m on a >= 16 m road, linking to >= 16 m and >= 12 m, within 300 m.
- >= 30 m: plot side >= 30 m on a >= 30 m road, linking to >= 30 m and >= 16 m, within 500 m.
Quote (clause 36(3)): "ที่ดินแปลงใดแปลงหนึ่งซึ่งมีด้านใดด้านหนึ่งกว้างไม่น้อยกว่า ๑๖ เมตร ติดถนนสาธารณะ ซึ่งใช้เป็นทางเข้าออกที่มีขนาดเขตทางไม่น้อยกว่า ๑๖ เมตร ... ในระยะไม่เกิน ๓๐๐ เมตร". A correction notice at the end of the Gazette amends the wording of clause 36 ("ริมถนนสาธารณะที่มีขนาดเขตทางตาม (๑) (๒) (๓) และ (๔) หรือริมถนนสาธารณะ"). Note: road width means right-of-way (ขนาดเขตทาง), not pavement width. Roads "สาย ก / สาย ข" widening projects count by their planned ROW. High on text; the exact legal reading of the corrected clause should be confirmed by a human.
The "30 m" in the user brief matches this: big residential (>10,000 m2) in orange zones needs a 30 m road or a station within 500 m.

### 3b. FAR bonuses (clauses 50-57)
Clause 51 lists five bonus triggers; clause 57 caps the total: "การเพิ่มอัตราส่วนพื้นที่อาคารรวมต่อพื้นที่ดิน ตามข้อ ๕๑ ถึงข้อ ๕๖ ให้มีอัตราส่วนพื้นที่อาคารรวมต่อพื้นที่ดินรวมกันเพิ่มได้ไม่เกินร้อยละยี่สิบ" = **combined bonus at most +20% of the base FAR.** High.
- Clause 52 affordable / existing-resident housing in a residential project: up to +20% FAR, with the added floor area at most 4x the affordable area provided; affordable = priced at least 20% below the project's average price/m2; low income = monthly income >=20% below Bangkok household average; for existing residents the project must be within 5 km of the original community.
- Clause 53 public open space / park on the plot: up to +20%, added area <= 5x the public open space; **applies in ย.8-ย.10 and พ.2-พ.5 and is worded for "อาคารสาธารณะ" (public buildings under the Building Control law)**. Whether a condominium counts as "อาคารสาธารณะ" for this clause is UNVERIFIED; do not offer this bonus to condo plots without a human check. Open space for the bonus must exclude the ordinary legally required open space.
- Clause 54 public parking within 500 m of mass-transit stations (and listed stations): up to +20%, 30 m2 of added GFA per extra public parking space; same "อาคารสาธารณะ" wording.
- Clause 55 water-retention area (>= 1 m3 per 50 m2 of land): +5% (more storage proportionally), max +20%. Wording is general ("ประเภทอาคาร") so not limited to public buildings.
- Clause 56 certified energy-saving building (Thai Green Building Institute or approved body): level 1 +5%, level 2 +10%, level 3 +15%, level 4 +20%.
Search-result support: Chula theses discuss these FAR Bonus measures (https://cuir.car.chula.ac.th/dspace/bitstream/123456789/52320/1/5773349125.pdf, not opened by me) and the one thesis finding few plots achieve FAR 10:1 in practice due to plot shape and road width (medium, secondhand).
**Not found:** any transit-oriented-development bonus beyond clause 54 (parking). Lat-lon specific bonuses (e.g. Makkasan/Bang Sue special areas, Rattanakosin conservation limits) were not researched: UNVERIFIED.

### 3c. Things that change FAR/OSR for a specific plot
- Plot must be inside the zone polygon per the annexed map; plots straddling a boundary: not specified in the text I read - UNVERIFIED.
- Open-space map zones (ล.1-ล.6, clauses 38-43: green recreation, road/river-edge, drainage retention) override: building rules in those strips are restricted. ที่โล่ง ล.4 (white with green hatching) forbids filling. Clause 34: land use must not conflict with the open-space map. Not detailed.
- Road-reservation (planned road widening, "ถนนสาย ก/ข") strips: land within is use-restricted (clause 45).
- Subdivision rule (FAR/OSR shared across subdivided plots).
- Conservation (Rattanakosin etc.) rules are in separate regulations: UNVERIFIED.

---

## 4. Recommendation

**Primary zone: ย.9 (brown, very-high-density residential in mass-transit service area): FAR 7:1, OSR 4.5% of total GFA, 50% of open space permeable/planted.**
Why:
1. Rules are clean and short: one FAR, one OSR, no condo size gate (unlike ย.5-ย.7, which cap residential buildings at 10,000 m2 unless 30 m road or 500 m of a station). The only road-width logic that matters is for hotels >80 rooms and offices >10,000 m2, which is optional to model.
2. Explicitly "condo land": brown colour, defined for areas "ซึ่งอยู่ในเขตการให้บริการของระบบขนส่งมวลชน" (clause 7(3)(ข)); 30 sub-areas on the map, so many real plots.
3. Data-rich: lies along BTS/MRT corridors, where most Bangkok condo launches and OSM building footprints are. A third-party GitHub project (Danish137/bangkok-zoning-feasibility-3D) also chose ย.9, confirming it is a sensible MVP slice and can be used as a cross-check (its numbers match mine).
4. FAR 7 with only 4.5% OSR gives a visibly interesting 3D result (tall, slab/tower) and a clean bonus story (+20% max = FAR 8.4).

**Candidate neighbourhoods (UNVERIFIED which plots are ย.9; must be confirmed by overlaying the zoning layer):**
- Sukhumvit (Asok - Phrom Phong - Thong Lo - Phra Khanong corridor). An AREA document (search summary; https://www.area.co.th/t/594) mentions "ย.9 และ ย.10 บริเวณสุขุมวิท FAR 7 และ 8"; low-medium confidence, need to verify on the map.
- Ratchada / Rama 9 / Huai Khwang (MRT Blue line) - heavy condo supply.
- Sathorn / Narathiwat / Chong Nonsi - caution: much of central Sathorn is likely commercial พ.4/พ.5 or ย.10, not ย.9. A forum post says Sathorn is C5 (FAR 10) - informal, low confidence.
- Also plausible: Phaya Thai / Ari / Sutthisan, Bang Na.
These names are from news/prior knowledge; none is verified at plot level.

**Second-choice zone: ย.10 (FAR 8:1, OSR 4%, brown, adjacent to CBD + transit)** - same rule structure as ย.9, so costs almost nothing to add, higher FAR gives stronger demos; only 13 sub-areas so fewer plots. Alternatives: ย.7 (orange, FAR 5, OSR 6%, 30 sub-areas, many plots, and demonstrates the "10,000 m2 needs 30 m road or 500 m of station" gate - good to show the road-width logic), or พ.3/พ.4 (red commercial, FAR 7/8). If the tool wants options with more real plots, offer ย.9 + ย.7; if more FAR drama, offer ย.9 + ย.10.

---

## 5. Open data availability of zoning polygons

- **data.go.th (Open Government Data of Thailand):** dataset "BDCTL_POLYGON" (https://dev.data.go.th/en/dataset/bdctl_polygon, seen only in search summary; the page failed TLS in my fetch). It is attributed to the BMA City Planning dept, refers to the BMA Building Control / building-use ordinance, uses WGS 1984 UTM 47N, format "Database" and links to an ArcGIS MapServer on cpudgiapp.bangkok.go.th; **licence "not specified"**. It is probably the BMA ordinance (building control) layer, NOT the colour-zone layer (UNVERIFIED which). No ready GeoJSON/shapefile download for the 2556 colour plan was found on data.go.th or data.bangkok.go.th.
- **BMA ArcGIS service for the 2556 colour plan:** per a third-party repo's data doc (https://raw.githubusercontent.com/Danish137/bangkok-zoning-feasibility-3D/main/docs/data-sources.md): ArcGIS service `DOL/LupDolWms`, layer 1 "ผังเมืองรวม 2556", host `3d-cpd.bangkok.go.th`; **"The BMA states no data licence"**; that repo notes the host is reachable only from a Thai network/VPN/proxy, that the layer omits white (unclassified) and military land, that the legally binding map is the one annexed to the Regulation (so plots within 10 m of a boundary should be flagged unverified), and that it cites Thai Copyright Act s.7 (laws/regulations not copyrighted) but says "Confirm with counsel before commercial redistribution." Secondhand; medium confidence. I could not reach the service (connection refused from this environment).
- The same repo says it ingested a converted GeoJSON export from github.com/Kanesuan/KNS.MAP (PR #6, 2026-10-10); my fetch of that repo's page did not confirm the zoning file exists. Treat as a lead only, licence unknown.
- Older/unrelated: Stanford/UT geodata has 1990 Bangkok land-use shapefiles (historical only).
- Verdict: **polygons exist as an official BMA ArcGIS web service (and probably can be exported/queried as GeoJSON via the REST API), but there is no confirmed open licence.** For a 48-hour build: (a) test the REST endpoint from a Thai IP or request the layer/KML from BMA CPUD; (b) fall back to hand-digitising only the demo plots from the annexed map; (c) always show a disclaimer and use the point-in-polygon result as indicative, with a "get an official land-use certificate (หนังสือรับรองการใช้ประโยชน์ที่ดิน/ใบอนุญาต) from the BMA" note.

---

## Source list
1. Royal Gazette text of the Regulation (mirror): https://download.asa.or.th/03media/04law/cpa/mr56-bma.pdf (primary; all zone/FAR/OSR/road/bonus text).
2. https://mgronline.com/qol/detail/9560000058229 (effective 16 May 2556).
3. https://www.home.co.th/hometips/topic-18413 (5-year term ending 15 May 2561).
4. https://en.wikipedia.org/wiki/Bangkok_Comprehensive_Plan (2013 = 3rd revision, current; 4th expected mid-2027).
5. https://www.nationthailand.com/news/general/40062056 (2013 plan outdated, remains in force; mid-2027).
6. https://thansettakij.com/real-estate/667968 (draft on display 10 Aug - 7 Nov 2026; 2013 plan in effect until replaced; neighbourhood changes).
7. https://www.tooktee.com/article/?cid=1332 (ย.8 FAR 6, OSR 5 cross-check; colour list).
8. https://github.com/Danish137/bangkok-zoning-feasibility-3D and its docs/data-sources.md (ย.9 cross-check; BMA service name; licence caveats).
9. https://dev.data.go.th/en/dataset/bdctl_polygon (open data listing; secondhand).
10. https://thaipublica.org/2020/05/draft-of-the-4th-bangkok-city-plan/ and https://www.thebangkokinsight.com/45400/ (DRAFT plan figures, not law).
11. https://www.area.co.th/t/594 (search summary only; Sukhumvit ย.9/ย.10).
12. https://cuir.car.chula.ac.th/dspace/bitstream/123456789/52320/1/5773349125.pdf and .../76175/1/6270036625.pdf (Chula theses on FAR bonus; seen in search results only, could not open).

## Unverified / needs a human
1. **Legal mechanism keeping the 2013 plan alive after 15 May 2561** (extension decree or Act 2562 transitional clause). Ask BMA CPUD or a lawyer; check the Gazette.
2. Exact 4th-revision timeline (posting dates conflict: 10 Aug - 7 or 9 Nov 2026; June 2026 per other sources) and expected effective date (mid-2027 vs late 2027).
3. **Which real plots/neighbourhoods are ย.9** (and ย.10, ย.7). Needs the polygon layer overlay; all neighbourhood names above are provisional.
4. **Licence and reachability of BMA zoning polygons** (3d-cpd.bangkok.go.th `DOL/LupDolWms` layer 1); whether a GeoJSON export is permitted; whether data.bangkok.go.th has a colour-plan layer.
5. Residential rules for ย.3 and ย.4, and the non-residential zones (อ., ก., ศ., ส.) were not fully read; ย.9 and ย.10 rows were read in full.
6. Whether a condominium is an "อาคารสาธารณะ" for bonus clauses 53 and 54 (probably not), and whether clause 51(2) public-space bonus can be claimed by a condo some other way. Human/lawyer check.
7. Building Control Act and BMA ordinance minimum open space, setbacks, height-vs-road-width, aviation and fire-access rules: NOT researched here (belongs to the building-rules track). The Regulation itself has no height cap for ย.8-ย.10/พ.2-พ.5.
8. Plots straddling a zone boundary or in open-space strips (ล.1-ล.6), road-reservation strips, Rattanakosin/other conservation or special-area rules: not researched.
9. The corrected wording of clause 36 (road frontage rules) should be re-read against the Gazette correction notice by a human before coding.
10. Chula thesis claims (few plots reach FAR 10:1; FAR bonus practice) are secondhand.
