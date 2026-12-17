# Design

## Context

MathType 7 can load its Word template before registering Inline. Checking FindKey alone can therefore select the wrong editor.

## Decisions

Check the active document and templates on activation. Preserve assigned keys. For a free Ctrl+Alt+Q, select the MathType Inline macro when its template is loaded and the existing EqnTide insertion macro otherwise. Use only the EqnTide template for session bindings. Verify context and command before release.

## Risks / Trade-offs

Limit registration to the tested US English language identifier to avoid AltGr conflicts. Other MathType versions may lack the Inline macro. Never redirect to EqnTide when MathType is loaded.

## Migration Plan

Replace the Word DOTM and restart Word. Restore the previous DOTM to roll back. No Desktop preference migration is needed.
