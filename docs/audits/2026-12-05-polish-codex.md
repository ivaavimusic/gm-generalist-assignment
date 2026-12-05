# Audit of the 5 Dec polish (Codex gpt-6-sol, medium)

Scope: `git diff 8dcb716..a99a086 -- web/src` (logo, flicker fix, 3D picking, road edge, hint, controls, Share and PDF report, drag fields, follow on move, inactive design cards, zone shading). Six findings, all fixed.

| # | Severity | Finding | Fix |
|---|---|---|---|
| 1 | High | Report could mix the moved plot with the previous plot's analysis | The live analysis now says whether it is for the plot and choices on screen (`fresh`); the report is offered only when it and the designs are fresh ("Download report, updating" otherwise) |
| 2 | High | Report could pair the rules with an old design, or one for another size | Designs are used only when fresh; with no design picked, the first fit design of the size picked in Rules is used, and the rules shown follow the design's own size |
| 3 | Medium | A size picked on an earlier plot could grey out every card on a new plot that lacks that size | `activeSize` ignores a picked size the plot does not have (designs panel and report) |
| 4 | Medium | "No design fits" in the PDF while designs were pending or failed | Three messages: could not be worked out, none built for the picked size, none fits |
| 5 | Medium | The report's "3D view" could be a top view | If the map is flat, the 3D image is taken from the standard tilted view framing the plot |
| 6 | Medium | Panning during the report's capture was undone by the camera restore | Map input is held still during the capture, and the camera is restored only if it is where the capture left it |

Verified in the browser: report from top view gives a tilted 3D image (pitch 55) then a top image, the map returns to the user's view, and a scroll during capture is ignored.
