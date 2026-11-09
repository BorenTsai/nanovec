# Tickets

One file per task: `V-XX-short-name.md`. Status is one of: `todo`, `in-progress`, `in-review`, `done`, `blocked`.

```markdown
# V-XX: title
Status: todo | Milestone: M1 | Depends on: V-YY

## Question
What we want to learn or build, in the user's terms.

## Refined
Precise and testable. Include the scale-ladder rung(s) it covers.

## Acceptance criteria
- [ ] checkable items, including evidence files under results/V-XX/

## Work log
- YYYY-MM-DD: what was done (implementer)

## Review
- Reviewer (correctness): PASS/FAIL, with findings
- Reviewer (simplicity): PASS/FAIL, with findings

## Answer / Evidence
Plain-language findings, each citing a results/V-XX file and the pasted lines.
```
