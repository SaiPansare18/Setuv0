skills.md: How to work in this codebase
This is the working method. Follow it in every session.

Starting a session

1. Read `CLAUDE.md`, then the documents it lists in order.
2. Check which iteration is next in `docs/iterations.md`, and confirm the previous one passed its acceptance checks.
3. Write a short plan before changing any code: the files you expect to touch, the tests you will add, and anything you are unsure about.
4. If the plan touches personal data, money, or legal text, check `docs/regulations.md` first.

Building a feature

* Create the database migration before the code that uses it. Every migration must apply cleanly from empty and be safe to re-run.
* Every new table gets row-level security policies and at least one test proving that the wrong role cannot read it.
* Put business rules on the server. The browser shows state and sends requests. It does not decide access.
* Use the logging helper for all log output. Never log raw request bodies, tokens, emails, phone numbers, or document contents.
* Keep components small and responsive. Check each screen at phone, tablet, and desktop widths.
* Use the design tokens only. Do not write colour values inline.

Testing

* Unit tests for scoring, metric calculation, token verification, and deadline logic.
* Database tests for row-level security, including each role's reads and writes.
* Integration tests for each user flow in the iteration.
* Manual checks: the scanner on a phone camera, a laptop webcam, and with the network turned off.
* Do not mark an iteration complete until every acceptance check in `docs/iterations.md` passes.

Commits and changes

* Small commits, each with a clear message that says what changed and why.
* One concern per commit: schema, server logic, UI, or tests. Avoid mixing them without reason.
* Do not commit secrets, `.env` files with real values, or generated files that include personal data.

When something is unclear

* Stop and ask. Do not guess on personal data, money, legal wording, or retention periods.
* If the spec and the code disagree, say so. Propose a change to the document, and wait for approval before changing behaviour.
* If you find an existing problem outside the current iteration, note it in the report and do not fix it unless it blocks the work.

Reporting at the end of an iteration
Use this structure:

1. What was built.
2. What was deliberately left out, and why.
3. How to run the acceptance checks, and their results.
4. Open questions and risks.

Things never to do

* Do not add a payment gateway, email sender, SMS, WhatsApp, or push provider in stage 1.
* Do not add tracking, advertising pixels, or analytics that collect personal data.
* Do not expose participant data to sponsors, in any view or export.
* Do not disable row-level security to make a test pass.
* Do not copy from other products.