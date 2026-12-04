# 02 - Building regulations (Bangkok) - research for rules engine

Track: BUILDING CONTROL law only (not land-use zoning). Researched 2026-12-04.
Confidence scale: high = read in the primary legal text (consolidated PDF) and consistent with a second source; medium = read in primary text but the PDF-to-text extraction was garbled or only one source; low = secondary source only. UNVERIFIED = could not be confirmed.

## 0. Method and honesty notes

- Primary texts were downloaded as PDFs and machine-read (pdfminer). Thai vowel/tone marks were frequently scrambled by the extraction, but numbers, clause numbers and word order were recoverable. Where a clause was badly scrambled I say so and mark it medium.
- Reading order of the legal hierarchy for a Bangkok plot (this matters for the engine):
  1. Building Control Act B.E. 2522 (as amended; No. 3 B.E. 2543 added the Act-level definitions of high-rise and extra-large building - quoted in the BMC report below).
  2. Ministerial Regulations under s.8: **No. 33 (B.E. 2535)** (high-rise + extra-large buildings; amended by No. 50 B.E. 2540, No. 42 B.E. 2537, No. 69 B.E. 2564), **No. 55 (B.E. 2543)** (general building form, open space, setbacks, height; clause 48 replaced by No. 61 B.E. 2550).
  3. **Bangkok ordinance "ควบคุมอาคาร พ.ศ. 2544"** (made under Act s.9/s.10; it repeats and in places tightens the ministerial rules; s.10 lets a locality add detail only if it does not conflict).
  4. Zoning (Bangkok comprehensive plan, FAR/OSR) is a separate track. NOTE: a 4th-revision Bangkok city plan is pending (see section 7).
- The "window/balcony 2 m / 3 m", "height <= 2 x distance to opposite road", "6 m fire-truck road", "23 m / 10,000 m2" rules all verified in primary text (see catalogue).
- Things I could NOT verify are listed in section 8. Do not hard-code them as law.

## 1. HEIGHT (relative to road, plot, neighbours)

### 1.1 Definition and how height is measured
- Reg 55 clause 44: "ความสูงของอาคาร" is measured vertically from road level or the ground level where the building is built up to the highest part of the building; for gable/hip roofs, measure to the top of the wall of the highest floor (not the ridge).
- Reg 33 clause 1 (and BMA ordinance definition (110)): high-rise = a building people can enter/use with height >= 23.00 m; measured from the ground level where built to the rooftop floor (ดาดฟ้า); for gable/hip roofs to the top of the highest-floor wall.
- Source: https://download.asa.or.th/03media/04law/cba/mr/mr35-33-upd69.pdf (Reg 33 consolidated) and https://www.yotathai.com/yotanews/rule55-buildinglaw (links to the Reg 55 consolidated PDF).

### 1.2 The "2 x distance to opposite road edge" rule
- Reg 55 clause 44 (read in the primary text): height at ANY point of the building must not exceed **2 x the horizontal distance** measured from that point, perpendicular to the road boundary on the OPPOSITE side of the nearest public road. In plain words: height <= 2 x (distance from the point to the far edge of the road in front). This is a 63.4-degree (2:1) plane rising from the far road edge. It is the only plane/angle rule found in the building law; no separate side/rear boundary plane or sky-exposure plane was found.
- Reg 55 clause 45 (medium - extraction scrambled): building between two public roads of unequal width, where the two roads are not more than 60 m apart: height at any point must not exceed 2 x the shortest horizontal distance perpendicular to the opposite boundary of the WIDER road (i.e. the wider road can be used).
- Reg 55 clause 46 (medium - scrambled): building on the corner of two unequal roads: same idea, measured to the opposite boundary of the wider road; length of the building along the narrower road is capped at 60 m (and 15 m for shophouses/row houses - number read as "15", medium-low).
- **Bangkok ordinance 2544 clause 49** (the Bangkok version, verified in the full text; clean quote from a second copy): "ความสูงของอาคารไม่ว่าจากจุดหนึ่งจุดใด ต้องไม่เกิน ๒ เท่าของระยะราบ ... ไปตั้งฉากกับแนวเขตถนนสาธารณะด้านตรงข้ามของถนนสาธารณะที่ใกล้อาคารนั้นที่สุด". Then an exception: "กรณีอาคารตั้งอยู่ริมหรือห่างไม่เกิน ๑๐๐ เมตร จากถนนสาธารณะที่กว้างไม่น้อยกว่า ๘๐ เมตร" - height may be calculated from the width of that widest road if the building has an access way at least 12 m wide to it (the second copy at lawplayer says exactly this; the ASA PDF text is scrambled but contains 100 m, 80 m and 12 m). Confidence medium: exact wording of the exception needs a human check.
- What counts as the road: "ถนนสาธารณะ" = a road open or tolerated for public passage whether or not a toll is charged (Reg 55 clause 1, Reg 33 clause 1). BMA ordinance defines "เขตทาง" (right of way) as the total width between the two plot boundaries including carriageway, footpath, planting strip, ditch etc. (cited in the BMC report). The Supreme Administrative Court (case Aor 1180/2558, described in the BMC report) ruled that the width is the actual existing width on the ground, not a future widening line.
- Roads under certain widths: there is NO separate height formula by road width; the width enters only through the 2:1 formula. But narrow roads trigger (a) setbacks (section 2.1) and (b) the 10 m / 18 m access conditions for high-rise (section 4.1). Practical effect: a plot on a <10 m soi cannot legally host a high-rise or extra-large building (Reg 33 clause 2 as applied by the court - see BMC report; Bangkok Post summary confirms).

### 1.3 Height limits from other triggers
- Building on the plot boundary (solid wall, no openings, with neighbour's written consent if <0.50 m from boundary): height <= 15 m (Reg 55 clause 50). Same: row-house replacement special cases <= 15 m (Reg 55 clause 34).
- Fence/wall on or within fence-height of the public road: <= 3 m above footpath/road (Reg 55 clause 47).

## 2. SETBACKS

### 2.1 From public roads (Reg 55 clause 41; BMA 2544 clause 50 - identical numbers)
- Road width < 6 m: building line >= 3 m from the ROAD CENTRELINE (applies to all buildings; no part of the building, only fences <= 2 m allowed in the setback strip per BMA 50).
- For buildings that are: taller than 2 storeys or > 8 m; large buildings (>1,000 m2 per BMA text; see 4.2); row houses/shophouses/townhouses; commercial buildings; factories; public buildings; warehouses; signs (except residential buildings <= 3 storeys or <= 10 m... BMA wording: "อาคารอยู่อาศัยสูงไม่เกิน 3 ชั้นหรือไม่เกิน 10 เมตร และพื้นที่ไม่เกิน 1,000 ตร.ม."):
  - road width < 10 m: setback >= 6 m from road CENTRELINE (so 1 m deeper than the road edge for a 10 m road).
  - road 10 m to 20 m: >= 1/10 of road width from road BOUNDARY (e.g. 12 m road -> 1.2 m).
  - road > 20 m: >= 2 m from road BOUNDARY.
- Corner plots (BMA 51 / Reg 55 clause 5): where public roads at least 3 m wide meet at an interior angle < 135 degrees, the corner must be cut with a chamfer of at least 4 m length at equal angles to both roads; no fence/wall/building part may project past it (BMA text mentions 8 m; medium).
- Awnings (Reg 55 clause 43, medium): awning or projecting architectural element over setback: lowest point >= 3.25 m above footpath, projection <= 50 cm from wall (as read; low-medium).

### 2.2 From plot (neighbour) boundaries
- Walls with openings (windows, doors, vents, light-wells) or balconies (Reg 55 clause 50; BMA 2544 clause 54):
  - building height <= 9 m (BMA: floors 1-2): opening/balcony edge >= **2.00 m** from boundary.
  - 9 m < height < 23 m (BMA: floor 3 and above or > 9 m): >= **3.00 m**.
  - A wall without openings may be built closer or on the boundary: solid wall, if closer than 0.50 m needs the neighbour's written consent; building on the boundary max 15 m high; the roof/deck edge facing the boundary needs a solid parapet >= 1.80 m high (Reg 55 clause 50; also clause 48(3)).
- Open space around every building (BMA 2544 clause 55; second copy confirmed): height <= 15 m: >= **1.00 m** all round (exception: houses with <= 300 m2 floor area); height > 15 m: >= **2.00 m** all round; this space cannot be shared with another building's space except with the space of a high-rise or extra-large building.
- Houses <= 300 m2: solid wall (no openings) may be < 1 m from boundary; if < 0.50 m, written neighbour consent (BMA clause 56).
- **High-rise (>= 23 m) and extra-large (>= 10,000 m2)**: Reg 33 clause 4: the outermost part of the building above ground must be >= **6.00 m** from neighbours' plot boundary and from public road; parts below ground level and foundations are excluded. (Medium-high: read from the amended text; extraction scrambled the object of "from".) This applies to the whole building, not only the openings. There is no 2 m/3 m window rule for these buildings - the 6 m rule overrides.
- Fire-truck road (Reg 33 clause 3): carriageway >= 6.00 m wide, free of roofing/obstruction, all round a high-rise or extra-large building (can overlap with the 6 m clear zone and with internal roads).
- Hard-to-reach combos the engine must NOT assume: no source was found for a setback that grows with height above 23 m (no "1/10 of height" etc.). Treat 6 m as the legal floor; the municipal reviewer may ask for more (UNVERIFIED).

### 2.3 Between buildings on the SAME plot (Reg 55 clause 48, as replaced by Reg 61 B.E. 2550; read in primary text)
Distances between walls with openings or balconies:
- both <= 9 m high: >= 4 m; one <= 9 m and one 9-23 m: >= 5 m; both 9-23 m: >= 6 m.
Solid wall to opening/balcony wall:
- solid wall bldg <= 15 m facing opening bldg <= 9 m: >= 2 m; facing 9-23 m: >= 3 m.
- solid wall bldg 15-23 m facing opening bldg <= 9 m: >= 2.50 m; facing 9-23 m: >= 3.50 m.
- Two solid walls, both 15-23 m: >= 1 m.
- Roof deck facing the other building: solid parapet >= 1.80 m.
- For two high-rises on the same plot the clause-48 table does not cover >= 23 m; the 6 m rule of Reg 33 clause 4 is to the plot boundary, not between towers. A tower-to-tower minimum was NOT found: UNVERIFIED.

### 2.4 Canals, rivers, lakes (Reg 55 clause 42)
- Building near a public watercourse (river, canal, ditch, drain): watercourse < 10 m wide -> building line >= 3 m from its boundary; >= 10 m wide -> >= 6 m; large water bodies (swamp, lake, sea) -> >= 12 m. Exempt: bridges, dams, fences, drainage pipes, ports, signs, ship docks, and open-air parking space.
- Plot adjacent to the Chao Phraya, canals etc.: also check irrigation / marine department zoning (not in building law) - UNVERIFIED.

### 2.5 Railways
- UNVERIFIED. No building-control clause on setback from railway land was found. The State Railway of Thailand owns its right-of-way; a human must check SRT rules. Do not invent a number.

## 3. COVERAGE AND OPEN SPACE (building-law level, not zoning OSR)

- Reg 55 clause 1 defines "ที่ว่าง" (open space): ground-level or roofless area free of structures including roofless car-park spaces, up to 1.20 m above ground (read from primary text, medium).
- Reg 55 clause 33 (primary text; garbled but numbers solid): each building/unit must have open space of at least:
  - residential and residential-complex ("อาคารอยู่อาศัยรวม" = condo/apartment): **30%** of the area of the LARGEST single floor of the building;
  - shophouse, commercial, factory, public and other buildings: **10%** of the area of the largest floor (30% if the building also has residential use).
- BMA ordinance 2544 clause 52 (garbled text and a clean copy at lawplayer): residential 30 in 100 parts and other buildings 10 in 100 parts, expressed against the **plot area** ("พื้นที่ที่ดิน"), plus shophouse front/rear/side space rules (front >= 6 m, rear >= 3 m, side gap >= 4 m for runs of 10 units/40 m).
  - **Conflict to resolve**: Reg 55 expresses the % against the largest floor; BMA 52 (per lawplayer's reading) against the plot. Because Bangkok's ordinance is applied in Bangkok, use the stricter (plot area) as default. Confidence: medium; needs a human to confirm against the gazette.
- **High-rise / extra-large (Reg 33 clause 6, as amended by No. 50)**: open space >= **30% of the plot area** used as the building site where the building is residential/condo; >= **10%** of the plot area for commercial/factory/public (if it also has residential use, then 30%). Confidence: high (read in primary text; matches second copy).
- BMA clause 52(6)-(7) (medium): non-residential buildings above 2 storeys/8 m must have open space linking to the public road: at least 12 m wide front space where on a public road; plus side space >= 1/6 of perimeter, connecting to front space; and a rear/side connected walkway >= 2 m for commercial/factory/public buildings. Open space must stay free of buildings, fences, walls, water ponds, pools, garbage points.
- Max coverage / "building coverage ratio" as a % cap: NOT found in the building law. The building law bounds coverage only indirectly via min open space. Tree planting area: not found at building-law level (the zoning OSR / "พื้นที่ว่างเพื่อสิ่งแวดล้อม" belongs to the zoning track) - UNVERIFIED here.

## 4. THRESHOLDS THAT TRIGGER EXTRA DUTIES

### 4.1 High-rise (>= 23.00 m) and extra-large (>= 10,000 m2) - Reg 33 (as amended by No. 50)
- Plot access (clause 2): total building floor area (all floors) <= 30,000 m2: one side of the plot at least **12.00 m long** must adjoin a public road with right-of-way >= **10.00 m**, that road continuous until it joins another public road. Total floor area > 30,000 m2: that road must be >= **18.00 m** right-of-way, and the 12.00 m frontage rule is the same. The frontage strip of plot leading to the building must be >= 12.00 m wide, continuous to the building footprint, and kept clear for fire-engine access. Source: BMC report quote of clause 2 https://bmc.go.th/wp-content/uploads/2020/06/48_2562.pdf and Reg 33 consolidated PDF (above). Confidence high. (Note: the older version only said 10 m road; clause 2 was rewritten by Reg 50 B.E. 2540.)
- Fire-engine road (clause 3): carriageway >= 6.00 m, free of roofing, all round the building.
- Distance to plot boundary (clause 4): >= 6.00 m (see 2.2).
- FAR cap (clause 5): total floor area of ALL buildings on the plot / plot area <= **10 : 1** (also applies if other buildings share the plot).
- Open space (clause 6): see section 3.
- Basements (clause 7): parts below ground need their own mechanical ventilation and wastewater systems; parts above ground... the levels lower than ground floor must not be used as dwellings (read in text; medium).
- Fire escape and lifts: clause 8: if basement floor 3 or deeper (or >= 7.00 m below street level) lifts and a pressurised fire stair from lowest floor to ground are needed; fire stair walls reinforced concrete >= 10 cm; stairs spaced <= 60 m apart along the route (medium - extraction scrambled). Clause 8 bis: fire-rated (>= 1 hour) walls/doors on non-fire stairs. Clause 8 tri: floor plans posted at each lift lobby.
- Lifts (clause 43-44): passenger lift capacity >= 630 kg; at least one fire-fighters' lift set in every high-rise.
- Bangkok ordinance adds structural fire resistance for high-rise/large buildings (clause ~100-112), glass facade wind design, smoke control for atriums (clause 68), etc. - not captured in detail.

### 4.2 "Large building" (อาคารขนาดใหญ่) - Reg 55 clause 1 and BMA clause (101)
- Total floor area over all floors, or any one floor, in one building > 2,000 m2; OR height >= 15 m and total floor area > 1,000 m2. (Quoted in the BMC report from BMA 2544 definition (101); consistent with Reg 55 clause 1.)
- Consequences: setback strip rule in 2.1; parking rule 1 per 120 m2 (section 5); fire/structural duties; EIA not automatic.

### 4.3 Extra-large building = total floor area (all floors) or any floor >= 10,000 m2 in one building (Reg 33 clause 1; BMA (102)).

### 4.4 EIA for condominiums
- A condominium/residential block must prepare an EIA report if it has >= **80 rooms** OR usable area >= **4,000 m2** (either one). Source: ONEP page https://www.onep.go.th/eia/ citing the National Environmental Quality Promotion and Conservation Act (No. 2) B.E. 2561 s.48. Confidence: medium (ONEP page does not cite the notification number). Hotels/other building types: not on that page - UNVERIFIED. Note the BMA ordinance (clauses ~68-70) separately sets wastewater treatment categories by bedrooms (>= 500 / 100-499 / <100 bedrooms) - different purpose.

### 4.5 Minimum plot frontage (non-high-rise)
- No general minimum plot frontage exists for ordinary buildings in the texts read, except: shophouse units >= 4 m wide, depth 4-24 m and >= 30 m2 ground floor (row house 24 m2) (Reg 55 clauses 2-3); and the 12 m / 10 m / 18 m road frontage for high-rise/extra-large (4.1). For other buildings access-road conditions come from the permit practice (BMA "ทางส่วนบุคคล / ทางสาธารณะ" definitions; BMA clause 87-89 on vehicle entrances). UNVERIFIED beyond that.

## 5. FLOOR AREA COUNTED IN FAR, AND PARKING

### 5.1 FAR (zoning, but needed for the engine)
- Reg 33 clause 5 (building law): FAR cap 10:1 for high-rise/extra-large using "พื้นที่อาคารรวมกันทุกชั้น" of all buildings on the plot (read in primary text, high).
- The zoning FAR (Bangkok city plan B.E. 2556) uses the same "total floor area of all floors of all buildings / plot area" idea (DPT and MGR articles define it so). **Which floor areas are excluded (parking, stairs, lifts, shafts, mechanical, refuge, balcony, rooftop, basement) was NOT found in any primary text during this research - UNVERIFIED.** Possible leads: the Bangkok city plan regulation B.E. 2556 definitions section, and the Chula thesis 6270036625 on FAR in the CBD. Do NOT implement exclusions without a human reading the gazetted plan.
- Partial building-law facts that are verified:
  - Roofless, ground-level parking up to 1.20 m is "open space" (ที่ว่าง), not floor area for open-space purposes (Reg 55 clause 1).
  - For the PARKING calculation only (BMA clause 83 end): floor area counted excludes toilets, lifts, safes and unoccupied document stores.

### 5.2 Parking (BMA 2544 clauses 83-88; verified in the primary text)
- Condominium / residential complex (clause 83(3)-84(3)): applies to units >= 60 m2: **1 car per unit** (per "ห้องชุด" of 60 m2 or more).
- Office (clause 83(6), 84(6), added 5 Dec): offices of 300 m2 or more of floor area per building: **1 car per 60 m2** of floor area. Medium (read in the scrambled table of the ordinance text).
- Large buildings (clause 84(16)): 1 car per **120 m2** of floor area (exceptions: factories/warehouses 240 m2). Rule: compute the use-specific number and the large-building number and apply the HIGHER ("ให้ถือที่จอดรถจำนวนที่มากกว่าเป็นเกณฑ์บังคับ"). Fractions round up (clause 85, medium).
- Space size (clause 86): 90-degree stall >= 2.40 x 5.00 m; parallel stall (or angle < 30 deg) >= 2.40 x 6.00 m; angle >= 30 deg >= 2.40 x 5.50 m. Drive aisle widths (clause 88): vehicle entrance >= 6 m (one-way >= 3.50 m); aisle for 90-deg parking >= 6 m; 30-60 deg >= 5.50 m; < 30 deg >= 3.50 m. Entrance centreline >= 20 m from the start of a road-junction curve (clause 89, medium). Off-plot parking must be <= 200 m walk (clause 87).
- Outside Bangkok the area rule is 240 m2 (Autospinn secondary).
- Secondary confirmation: https://www.autospinn.com/2022/05/condo-car-parking-law-89798 (60 m2 units / 120 m2 / take the larger).
- Pending reform: JLL reports a plan to cut parking by up to 25% near 20 designated rail stations, with 6 m2 of public space per car space saved, set for 2027; Nation Thailand reports a similar 25% cut in the draft plan and RESAM lobbying to scrap parking near stations. Not law yet - UNVERIFIED which version applies when the project is permitted.

## 6. PRACTICAL DESIGN NUMBERS (legal minimum vs rule of thumb)

Legal minimums (verified in Reg 55 / BMA 2544):
| Item | Number | Source | Note |
|---|---|---|---|
| Habitable unit in residential complex/condo | >= 20 m2 per unit (usable living area) | Reg 55 clause 19 | The "24 m2" rule could NOT be found; independent source (Marketeer) also says 20 m2 |
| Bedroom | narrowest side >= 2.50 m; area >= 8 m2 | Reg 55 clause 20 | |
| Clear vertical distance (ระยะดิ่ง) | residential rooms, hotel rooms, corridors, row houses: >= 2.60 m; office/classroom/dining/factory: >= 3.00 m; sales rooms/meeting/warehouse/market: >= 3.50 m; shophouse ground floor 3.50 m / upper 3.00 m; balcony 2.20 m | Reg 55 clause 22 | Wording "ระยะดิ่ง" read as floor-to-ceiling clear height; medium (could be floor-to-floor; needs human confirm) |
| Corridor width | residential house 1.00 m; condo/apartment/hostel/office/public/commercial 1.50 m | Reg 55 clause 21 | |
| Main stair, condo/office/etc. | clear width >= 1.20 m (upper floors <= 300 m2 total) else >= 1.50 m (or 2 stairs each >= 1.20 m); riser <= 18 cm; tread >= 25 cm; landing every 4 m rise; headroom >= 2.10 m; travel to a stair <= 40 m | Reg 55 clauses 24-25 | |
| Main stair, house | width >= 0.80 m (BMA 0.90 m); riser <= 20 cm; tread >= 22 cm | Reg 55 clause 23 | |
| Fire stair | required for buildings >= 4 storeys up to 23 m (or 3 storeys with roof deck >16 m2); width >= 0.80 m (Reg 55) / >= 0.90 m (BMA clause 41-42 up to 1.50 m); doors >= 0.80 x 1.90 m; landing/forecourt >= 1.50 m | Reg 55 clauses 27-32; BMA 41-42 | use the stricter BMA value |
| Passenger lift (high-rise) | >= 630 kg capacity; >= 1 fire-fighter lift | Reg 33 clauses 43-44 | |
| Refuse | >= 2.40 L per person per day for residential | Reg 33 clause 39 | |
| Natural ventilation openings | >= 10% of room floor area | Reg 33 clause 9 (high-rise) | |

Industry rules of thumb - ALL UNVERIFIED, no source retrieved, use only as editable defaults and label as "assumption" in the UI:
- Residential floor-to-floor 3.0-3.3 m; net/gross efficiency 70-80% for condo towers; tower floor plates 600-1,200 m2 typical in Bangkok; lift count one per ~ 80-100 units; condo core ~ 15-20% of floor plate; minimum marketed studio ~ 22-30 m2.
- Only data point found: Bangkok studio survey of 55 projects: mean 27.56 m2, min 21, max 38 (secondary, via the search engine summary of a Chula thesis) - low confidence.

## 7. Pending / changing law (check before shipping)

- Bangkok comprehensive city plan 4th revision: draft with reduced parking near rail and higher FAR in some zones; JLL says implementation 2027. Zoning track should own this but it changes parking (5.2).
- Reg 33 amendments: No. 69 B.E. 2564 changed Chapter 2 (ventilation/electric/fire safety systems; added emergency-patient lift and AED duties for public buildings per the ASA summary). Cabinet has approved in principle a further amendment of Reg 33 fire-safety for high-rise (news, no date) - UNVERIFIED.
- A BMC (Bangkok council) 2019 sub-committee drafted a new Bangkok building ordinance after the Ratchadamri "Etas" case (right-of-way width). Status unknown.
- Court-driven rule: right-of-way width is measured as it exists on the ground (Supreme Admin. Court, Aor 1180/2558).

## 8. RULE CATALOGUE (for the rules engine)

Units: metres (m), square metres (m2). "Plot polygon" = surveyed boundary; "road edge" = public road right-of-way boundary (เขตทาง) nearest/opposite; "H" = building height as defined in 1.1; Confidence: H/M/L.

| ID | Plain-English rule | Formula | Inputs | Source | Conf |
|---|---|---|---|---|---|
| H-01 | Height measured vertically from road/ground level to highest part (to wall top for hip/gable) | H = z_top - z_ground | ground level, roof geometry | Reg 55 cl.44; Reg 33 cl.1 | H |
| H-02 | Height at any point <= 2 x horizontal distance to opposite road edge of nearest road | for every point p: H(p) <= 2 * d_perp(p, opposite_edge(nearest_road)) | plot polygon, road width, road centreline/edges, setback | Reg 55 cl.44; BMA 2544 cl.49 | H |
| H-03 | Two roads <= 60 m apart: use the wider road's opposite edge | as H-02 with wider road | both road widths, gap | Reg 55 cl.45 | M |
| H-04 | Corner of two unequal roads: use wider road; length along narrower road <= 60 m (15 m for shophouse rows) | as H-02; L_narrow <= 60 | both roads | Reg 55 cl.46 | M |
| H-05 | Bangkok exception: building on/within 100 m of a road >= 80 m wide may take height from that road's width if it has access >= 12 m wide to it | H <= 2 * (width of 80 m road + distance) | distance to wide road, access width | BMA 2544 cl.49 (lawplayer quote) | M |
| H-06 | High-rise = H >= 23.00 m (triggers Reg 33 pack) | flag if H >= 23.00 | H | Reg 33 cl.1; BMA (110) | H |
| H-07 | Building on boundary (solid wall, no openings): H <= 15 m | H <= 15 | boundary contact, openings | Reg 55 cl.50 | H |
| H-08 | Fence/wall near road <= 3 m above footpath | h_fence <= 3 | | Reg 55 cl.47 | H |
| S-01 | Road < 6 m wide: building line >= 3 m from road centreline | dist(centre, building) >= 3 | road width, centreline | Reg 55 cl.41; BMA 50 | H |
| S-02 | Building > 2 storeys or > 8 m, large, commercial etc. on road < 10 m: >= 6 m from centreline | dist(centre) >= 6 | road width, storeys/H, use | Reg 55 cl.41(1); BMA 50(1) | H |
| S-03 | Same buildings, road 10-20 m: >= road_width/10 from road edge | dist(edge) >= W/10 | road width | Reg 55 cl.41(2) | H |
| S-04 | Same buildings, road > 20 m: >= 2 m from road edge | dist(edge) >= 2 | road width | Reg 55 cl.41(3) | H |
| S-05 | Corner plot chamfer >= 4 m at roads >= 3 m wide, angle < 135 deg | cut length >= 4 | corner angle | Reg 55 cl.5; BMA 51 | M |
| S-06 | Openings/balconies on walls facing a neighbour: >= 2 m if H <= 9 m (floors 1-2) | dist(boundary) >= 2 | H or floor no. | Reg 55 cl.50(1); BMA 54 | H |
| S-07 | Same, 9 m < H < 23 m (floor 3+): >= 3 m | >= 3 | H | Reg 55 cl.50(2); BMA 54 | H |
| S-08 | Solid wall may sit closer; < 0.50 m needs written neighbour consent; parapet >= 1.80 m | consent flag | wall type | Reg 55 cl.50 | H |
| S-09 | Open space around building: >= 1 m (H <= 15 m), >= 2 m (H > 15 m); houses <= 300 m2 exempt from 1 m | clearance >= 1 or 2 | H, area | BMA 55 | H |
| S-10 | HIGH-RISE / extra-large: whole building above ground >= 6.00 m from neighbours' boundary and public road | dist(boundary) >= 6 for z >= 0 | H, area, polygon | Reg 33 cl.4 | M |
| S-11 | Same-plot buildings: opening-to-opening 4 / 5 / 6 m (<=9 & <=9 / <=9 & 9-23 / 9-23 & 9-23) | see 2.3 | building heights, wall types | Reg 55 cl.48 (Reg 61) | H |
| S-12 | Same-plot solid-to-opening: 2 / 3 / 2.5 / 3.5 m ; solid-to-solid (15-23 m) 1 m | see 2.3 | | Reg 55 cl.48 | H |
| S-13 | Canal/river < 10 m wide: >= 3 m; >= 10 m: >= 6 m; lake/sea: >= 12 m | dist(water edge) | water body width | Reg 55 cl.42 | H |
| S-14 | Railway setback | none found | | | UNVERIFIED |
| S-15 | Fire-engine road: clear carriageway >= 6.00 m around high-rise/extra-large | width >= 6, no roof | | Reg 33 cl.3 | H |
| O-01 | Residential/condo: open space >= 30% (Reg 55: of largest floor; BMA: of plot) | OS >= 0.30 * A_ref | plot area; largest floor | Reg 55 cl.33; BMA 52(1) | M (basis conflict) |
| O-02 | Other uses: open space >= 10% (30% if any residential use) | OS >= 0.10 * A_ref | | Reg 55 cl.33; BMA 52(2) | M |
| O-03 | High-rise/extra-large residential: open space >= 30% of plot; non-residential >= 10% | OS >= 0.30/0.10 * A_plot | plot area, use | Reg 33 cl.6 | H |
| O-04 | Roofless ground parking <= 1.20 m counts as open space | | | Reg 55 cl.1 definition | M |
| O-05 | Max building coverage % / tree area | none at building-law level | | | UNVERIFIED |
| T-01 | Large building: any floor or total > 2,000 m2, or H >= 15 m and total > 1,000 m2 | flag | floor areas | Reg 55 cl.1; BMA (101) | H |
| T-02 | Extra-large: total (or any floor) >= 10,000 m2 | flag if GFA >= 10000 | GFA | Reg 33 cl.1 | H |
| T-03 | High-rise/extra-large plot access: total <= 30,000 m2: 12 m frontage on road ROW >= 10 m; > 30,000 m2: ROW >= 18 m | check frontage_length >= 12, road_ROW >= 10 or 18 | frontage, ROW, GFA | Reg 33 cl.2 (Reg 50) | H |
| T-04 | Access strip to building >= 12 m wide, continuous, clear for fire engines | width >= 12 | | Reg 33 cl.2 para 3 | H |
| T-05 | High-rise/extra-large FAR cap 10:1 (all buildings on plot) | sum(GFA)/A_plot <= 10 | GFA, plot area | Reg 33 cl.5 | H |
| T-06 | Condo EIA if >= 80 rooms or >= 4,000 m2 usable area | flag | units, area | ONEP / Act No.2 B.E. 2561 s.48 | M |
| T-07 | Lifts: >= 630 kg passenger lift; >= 1 fire lift (high-rise) | | | Reg 33 cl.43-44 | H |
| T-08 | Fire stair needed: >= 4 storeys to 23 m (Reg 55) / high-rise per Reg 33 | | storeys | Reg 55 cl.27; Reg 33 cl.8 | M |
| F-01 | FAR exclusions (parking, shafts, refuge, balcony, etc.) | UNVERIFIED | | | UNVERIFIED |
| F-02 | Aggregate GFA = sum of all floors of all buildings (for T-05) | | | Reg 33 cl.5 | H |
| P-01 | Condo parking: 1 car per unit >= 60 m2 | N1 = count(units >= 60 m2) | unit areas | BMA 2544 cl.83(3), 84(3) | H |
| P-02 | Large building: 1 car per 120 m2 floor area (excl. toilets, lifts, vaults, unoccupied stores) | N2 = ceil(A/120) | areas | BMA 84(16), 83 | M |
| P-03 | Parking required = max(N1, N2) | | | BMA 84(16) | M |
| P-04 | Stall size 2.40 x 5.00 (90 deg); aisle >= 6.00; entrance >= 6.00 (one-way 3.50) | geometry | | BMA 86-88 | H |
| P-05 | Possible 25% parking reduction near rail (new plan) | N*0.75 | station distance | JLL; Nation | UNVERIFIED |
| D-01 | Min unit area in condo >= 20 m2 | A_unit >= 20 | unit area | Reg 55 cl.19 | H |
| D-02 | Bedroom >= 8 m2, narrow side >= 2.50 m | | | Reg 55 cl.20 | H |
| D-03 | Clear height: 2.60 m residential rooms/corridors; 3.00 office; 3.50 retail/meeting | | use | Reg 55 cl.22 | M |
| D-04 | Corridor width >= 1.50 m for condo; stair >= 1.20 / 1.50 m | | | Reg 55 cl.21,24 | H |
| D-05 | Stair travel distance <= 40 m to nearest stair | | | Reg 55 cl.25 | H |
| D-06 | Stall/unit 24 m2 minimum | NOT a legal rule found | | | UNVERIFIED |

## 9. Source list

Primary / near-primary
1. Ministerial Regulation No. 55 B.E. 2543 (consolidated, Reg 61 B.E. 2550 replaced cl.48): https://data.yotathai.org/legacy/uploads/2/8/0/3/28039899/%E0%B8%81%E0%B8%8E%E0%B8%81%E0%B8%A3%E0%B8%B0%E0%B8%97%E0%B8%A3%E0%B8%A7%E0%B8%87%E0%B8%89%E0%B8%9A%E0%B8%B1%E0%B8%9A%E0%B8%97%E0%B8%B5%E0%B9%88_55_%E0%B8%9E%E0%B8%A3%E0%B8%9A.%E0%B8%84%E0%B8%A7%E0%B8%9A%E0%B8%84%E0%B8%B8%E0%B8%A1%E0%B8%AD%E0%B8%B2%E0%B8%84%E0%B8%B2%E0%B8%A3_update.pdf (page https://www.yotathai.com/yotanews/rule55-buildinglaw). Quoted: "ความสูงของอาคาร ... ต้องไม่เกินสองเท่าของระยะราบ วัดจากจุดนั้นไปตั้งฉากกับแนวเขตด้านตรงข้ามของถนนสาธารณะที่อยู่ใกล้อาคารนั้นที่สุด".
2. Ministerial Regulation No. 33 B.E. 2535 consolidated (Nos. 42, 50, 69): https://download.asa.or.th/03media/04law/cba/mr/mr35-33-upd69.pdf
3. Bangkok ordinance on building control B.E. 2544: https://download.asa.or.th/03media/04law/cba/bb/bb44-03.pdf ; second copy used for clean quotes of cl.49, 52, 54, 55: https://lawplayer.com/th/act/pythainlp_913eb25903dfb0d1
4. Bangkok Metropolitan Council sub-committee report on high-rise and large building law (quotes Act definitions, Reg 33 cl.1-5, BMA definitions, court ruling): https://bmc.go.th/wp-content/uploads/2020/06/48_2562.pdf
5. Council of State advice 613/2541 on Reg 33 cl.2: https://comment.ocs.go.th/main/download/dlf/pdf/%E0%B9%80%E0%B8%A3%E0%B8%B7%E0%B9%88%E0%B8%AD%E0%B8%87%E0%B9%80%E0%B8%AA%E0%B8%A3%E0%B9%87%E0%B8%88%E0%B8%97%E0%B8%B5%E0%B9%88%20%E0%B9%96%E0%B9%91%E0%B9%93-%E0%B9%92%E0%B9%95%E0%B9%94%E0%B9%91
6. ONEP EIA page: https://www.onep.go.th/eia/

Secondary
7. Sanook summary of building-law numbers (cross-checked with 1-3): https://www.sanook.com/women/229021/
8. Autospinn condo parking: https://www.autospinn.com/2022/05/condo-car-parking-law-89798
9. Bangkok Post on narrow-soi rule (summary, not read in full): https://www.bangkokpost.com/business/news/1676200/high-rises-skirt-law-to-spring-up-in-narrow-sois
10. Nation Thailand fire-access 6 m / 23 m / 10,000 m2 summary: https://www.nationthailand.com/news/general/40069165
11. JLL parking reform: https://www.jll.com/en-au/insights/bangkoks-parking-reform-faces-market-reality ; Nation on RESAM: https://www.nationthailand.com/business/40068634
12. Marketeer (20 m2 legal minimum): https://marketeeronline.co/archives/305714
13. Chula paper on BMA 2544 permit drawings (setbacks most misunderstood area): https://so05.tci-thaijo.org/index.php/sarasatr/article/download/272771/183891/1143741

## 10. UNVERIFIED / NEEDS A HUMAN

1. FAR exclusions (parking, basement, stairs, lifts, shafts, mechanical, refuge floor, balcony, rooftop) - not found; read the gazetted Bangkok city plan B.E. 2556 (and any 4th revision) definitions.
2. BMA clause 52 basis: % of plot area (BMA, per lawplayer) vs % of largest floor (Reg 55 cl.33). Confirm with the gazette; default to plot area.
3. BMA clause 49 exception wording (80 m road / 100 m / 12 m access) and Reg 55 clauses 45-46 details (extraction scrambled).
4. Reg 33 clause 4 six-metre rule: confirm the exact object (neighbour boundary vs. also public road) and measurement point on the gazette text.
5. Any setback growing with height above 23 m, and tower-to-tower distance on one plot - none found.
6. Railway setback; canal setback interaction with the Treasury/irrigation department rights.
7. "Minimum 24 m2 condo unit" - not found; legal minimum found is 20 m2 (Reg 55 cl.19). Check any BMA or Condominium Act regulation, or whether 24 m2 is a lender/market convention.
8. Whether "ระยะดิ่ง" in Reg 55 cl.22 is floor-to-ceiling or floor-to-floor.
9. All industry rules of thumb in section 6 (floor-to-floor, efficiency, plate size, lift ratio) - no source.
10. Minimum plot frontage for non-high-rise buildings; plot access practice (private road, soi width) - only high-rise rule is verified.
11. EIA thresholds for hotels/mixed use and for high-rise buildings that are not condos; the exact notification number.
12. Parking reform timing and which version binds a given permit date.
13. Condominium Act specifics (common property %, unit sale area rules) were not researched in detail; only the Building Control definitions of "อาคารชุด" were used.
14. Amendments after B.E. 2564 to Reg 33 (cabinet-approved fire-safety amendment) and any new Bangkok building ordinance.
