# regulations.md: Legal and privacy rules for the code

This is a working summary for engineers. It is not legal advice. A lawyer and a chartered accountant must review it before launch, and the founder is responsible for final decisions.

## 1. Personal data (Digital Personal Data Protection Act, 2023)

**Purpose and consent**
- Collect personal data only for a stated purpose, and only what that purpose needs.
- Show a notice before collection that says what is collected, why, how long it is kept, and how to complain.
- Record consent with a time and a version of the notice it refers to.
- Consent can be withdrawn. Withdrawing stops further processing and triggers deletion where the purpose no longer applies.

**Children (under 18)**
- Before processing a child's personal data, obtain verifiable consent from a parent or guardian.
- Do not track children or show them targeted advertising.
- Do not process a child's data in ways likely to cause harm.
- At registration, ask for age or date of birth. If the person is under 18, hold the account in a restricted state until guardian consent is recorded.

**Security and breaches**
- Apply reasonable security safeguards (see `docs/security.md`).
- Report personal data breaches to the Data Protection Board and to affected people, as the Act and its rules require. Prepare a breach response plan before launch.

**Grievances**
- Publish a named grievance officer and a contact route in the privacy notice. The founder is the initial grievance officer.
- Respond to complaints within the time the rules set. Log each complaint with its status, without the personal details in the log.

**Retention (see section 4)**
- Erase personal data when its purpose ends, unless a law requires it to be kept.

## 2. Digital agreements (Information Technology Act, 2000)

- Digital signatures and electronic records are recognised under the Act, but the signing process must be reliable.
- Store, for each signature: signer identity, the time, the template version, a hash of the exact document, and the IP address only if the privacy notice says so.
- Signed records must be retrievable as they were signed, even after the terms change.
- Check with a lawyer whether any agreement needs stamp duty in the state where it is signed. Build the signing flow so that stamping can be added without a rewrite.

## 3. Tax records (GST and income tax)

- Invoices, payment records, and related tax records must be kept for the period the tax rules require. Under current GST rules, this is generally six years from the end of the financial year, and a chartered accountant should confirm the exact period.
- These records are not deleted under the 45-day personal-data rule. They are kept under the financial retention class.
- Invoices must carry the seller's GST number, the buyer's details where required, the supply description, the tax rate, and the tax amount.
- Platform fees are shown to both parties and taxed as the accountant advises.
- Tax deduction at source may apply to some payments. Build the data fields so that deduction can be recorded later, even though no payment flow exists in stage 1.

## 4. Retention schedule

| Data | Class | How long | After that |
|---|---|---|---|
| Participant name, email, cohort, team members | Personal | Until 45 days after event completion | Deleted |
| Registration and pass records | Personal | Until 45 days after event completion | Deleted |
| Check-in and food records (identified) | Personal | Until 45 days after event completion | Deleted |
| Staff emails and roles | Personal | Until 45 days after event completion | Deleted |
| Q&A content and submissions with personal details | Personal | Until 45 days after event completion | Deleted |
| Verification documents | Personal, sensitive | Deleted automatically after decision (default 30 days; confirm) | Deleted from storage |
| Organiser and sponsor account details | Personal | While the account is active, then as the privacy notice states | Deleted or anonymised |
| Aggregate metric snapshots (no personal data) | Aggregate | Kept until the organiser deletes the event, or for the term of a signed agreement if longer (to confirm) | Deleted |
| Signed agreements and signature records | Financial and legal | As the accountant and lawyer advise | Retained, then deleted |
| Invoices and payment records | Financial | As tax rules require | Retained, then deleted |
| Audit log | Security | Set by the founder (proposed: 12 months) | Deleted |
| Backups | Security | Stated in the privacy notice (to confirm) | Overwritten on schedule |

## 5. Deletion job rules

- Runs daily. Deletes only the rows and files in the personal class whose deadline has passed.
- Logs counts only, for example "412 records deleted". Never log the deleted data.
- Failures are logged with counts and the failing step, and retried.
- The job never deletes financial, legal, or aggregate records.

## 6. Receipts

- The offline receipt for an event contains the deal terms, the transaction history, and the final aggregate metrics.
- It contains no participant names or emails.
- The receipt is generated before personal data is deleted.

## 7. Things the platform must not do

- Sell or share personal data with anyone.
- Show personal data to sponsors, in any view, export, or receipt.
- Track children or show them targeted advertising.
- Keep personal data after its deletion date, in logs, analytics, or error reports.
- Process any payment in stage 1. Payment is added later, with its own review.

## 8. Open items for the founder and advisers

- Final retention period for verification documents.
- Final retention period for the audit log.
- Whether backups are overwritten within a fixed number of days, and what the privacy notice says.
- Stamp duty treatment of signed agreements, by state.
- The exact GST record-keeping period, confirmed by an accountant.
- The grievance officer's contact details, published in the privacy notice.