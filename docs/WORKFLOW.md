# Setuva Workflow

## Roles
- Claude: technical lead. Writes complete files, commands and prompts. Reviews results.
- ChatGPT: checks product alignment and reviews completed work.
- Founder: runs commands in VS Code and Terminal, approves each batch, handles git push.
- Cursor: optional. If used, it reads .cursor/rules and .cursor/skills.

## Cycle
1. Claude proposes a batch with exact files and commands.
2. ChatGPT checks product alignment.
3. Founder approves and runs it.
4. Founder sends the command output back.
5. Claude reviews, fixes, and suggests a commit message.
6. Founder commits and pushes.

## Rules
- Files are written with cat and EOF, with no triple backticks inside file contents.
- Never combine batches. Never skip approval.
- Product rules in docs/PRD.md are not changed without founder approval.
- Organizer-initiated sponsorship is non-negotiable in Version 1.
- Sponsors own packages.
