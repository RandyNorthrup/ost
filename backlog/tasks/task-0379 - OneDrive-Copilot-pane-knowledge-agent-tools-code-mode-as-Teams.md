---
id: TASK-0379
title: 'OneDrive Copilot pane: knowledge agent tools (code mode) as Teams'
status: Done
assignee:
  - '@t379b'
created_date: '2026-11-28T02:13:00Z'
updated_date: '2026-11-30T04:36:00Z'
labels:
  - desktop
  - files
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-0372 AC#4. With your OneDrive's page context saying isKnowledgeAgentEnabled (ost-test1: true), Teams' OneDrive app sets up OneDrive's knowledge agent in the Copilot pane (Summarize and Ask a question): it answers the page's request-tool-registration with registerRemoteTools (tool schemas its knowledge agent runtime, loaded from the page context's kaToolsUrls, defines), sends updateKnowledgeAgentState {scenario, kaToolsUrls, kaToolsDevMode, webUrl, webTitle, listTitle, sharePointIds, eligibleCodeModePrimitives, currentPivot}, and then runs Copilot's execute_plan tool calls: JavaScript Copilot writes, run in a sandbox against about a hundred code-mode primitives (files.read, email.send, automation.*, …) with codeModePrimitiveProgress and completeToolInvocation (captured on winpc 2026-11-26; docs/spec/onedrive-rows.md "The knowledge agent"). OST hosts chat.aspx but none of that runtime, so it leaves the state out (announcing it without the tools would make Copilot plan calls nobody runs).

Built so far: the Copilot pane (OdspCopilotPane.qml) with Summarize and Ask a question, the messenger, tokens; OST answers request-tool-registration as unsupported.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ask a question and Summarize register OneDrive's knowledge agent tools and send its state as Teams does, when the page context enables it
- [x] #2 Copilot's execute_plan calls run in a sandbox against the same primitives with Teams' progress and completion messages, checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Research (Teams 26304 / OneDrive odsp-web-prod_2026-11-13.013, read from the public CDN bundles):
- Chat page (chatodsp) loads the tool manifest itself from kaToolsUrls (knowledge-agent-tools/tools-manifest.json: 185 tools, 175 code-mode primitives with input/output signatures, sideEffect, requiresConfirmation). It shows Copilot only the manifest tools whose names the HOST registered, and builds the code-mode catalog from the host's eligibleCodeModePrimitives. So the host decides exactly which tools and primitives Copilot may use.
- Host (Teams' OneDrive app, file-browser-odb-teams chunks 740/633/2003/2097): notifications request-tool-registration -> command registerRemoteTools {toolSchemaJSONStrings, registeredToolSchemaJSONStrings, noOrchestrationRegisteredToolSchemaJSONStrings}; open-successful -> updateKnowledgeAgentState; request-tool-invocation {toolId, toolName, argsJSONString} -> completeToolInvocation {toolId, resultJSON, error?}; per primitive call codeModePrimitiveProgress {phase started|finished, callId, path, sideEffect, input, output, startedAt, endedAt, errorCode}; writes that need it: requestCodeModeConfirmation / complete-code-mode-confirmation (120 s).
- Teams' sandbox: QuickJS compiled to WASM inside a hidden iframe sandbox="allow-scripts" (opaque origin) whose CSP is default-src 'none'; connect-src 'none'; the plan runs as an async function with globals tools (a shim whose every call is __hostCall(path, json)), context, data, ITEMS, LISTS, FOLDERS; calls leave the VM in batches (toolCallBatch) and come back as toolResults. Limits: 992 MB VM heap, 1 MB stack, 300 s per plan, 120 s per call, 500 calls, 6 in parallel, 2,000,000-character result. The host checks every call against the allowlist it announced.

Design (narrow):
1. Sandbox = the same engine (QuickJS, rquickjs 0.14) in a separate process: ost-desktop --ka-sandbox, started with an empty environment, cwd /, stdin/stdout pipes only, stderr null. Before it reads any plan it sets rlimits (data 1.5 GiB, CPU 330 s, no core) and PR_SET_NO_NEW_PRIVS, and installs a seccomp filter (seccompiler) that allows only read/write on its pipes, memory (brk, mmap/mprotect without PROT_EXEC, munmap, mremap, madvise), futex, clocks, getrandom and exit; open, socket, connect, execve, clone and everything else kill it. The VM has no fetch, require, import, std/os modules; memory limit and an interrupt deadline. All its messages are untrusted: the parent caps sizes and checks each call's path against the announced list.
2. Primitives (read-only, only the signed-in user's own OneDrive library; any other web, list or host is refused): context.now, context.getDateTimeInfo, context.onedrive, context.currentList, files.find, files.read. Writes, confirmations and the other ~120 primitives are not announced, so Copilot never plans them.
3. Host wiring in OdspCopilotPane: chat configure isKnowledgeAgent when the page context enables it; registerRemoteTools with execute_plan only; updateKnowledgeAgentState on open-successful with eligibleCodeModePrimitives = the six; request-tool-invocation -> backend odspKaRun (spawns the sandbox, runs calls with OST's SharePoint token, streams codeModePrimitiveProgress), then completeToolInvocation with Teams' result shape.
4. Tests: VM escapes (fetch/require/import/std/Function-based globals), timeout, memory, stack, call budget, unknown path; seccomp child denied open/socket. Live: Ask a question about ost-test1's test files beside Teams desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (2026-11-27, OneDrive odsp-web-prod_2026-11-13.013 from the public CDN): the chat page (chatodsp, chunk 144) loads knowledge-agent-tools/tools-manifest.json itself and exposes to Copilot only the tools the host registered and the code-mode primitives the host announced; the host (file-browser-odb-teams chunks 740/633/2003/2097) answers request-tool-registration with registerRemoteTools, sends updateKnowledgeAgentState on open-successful, runs request-tool-invocation(execute_plan) and answers completeToolInvocation; primitive progress is codeModePrimitiveProgress; writes it marks use requestCodeModeConfirmation (120 s). Teams' sandbox: QuickJS (WASM) in a hidden sandbox="allow-scripts" iframe, CSP default-src 'none'; connect-src 'none'; 992 MiB heap, 1 MiB stack, 300 s/plan, 120 s/call, 500 calls, 6 parallel, 2,000,000-char result.
- Built: desktop/src/ka_sandbox.rs (QuickJS via rquickjs 0.14 in `ost-desktop --ka-sandbox`: env cleared, cwd /, only its pipes, rlimits CPU 330/340 s, data 1.5 GiB, no core/file writes, fds closed, seccomp allow-list that kills on open/socket/exec/clone; VM memory 992 MiB + interrupt deadline; parent caps lines at 24 MiB, checks every call against the announced list, 500-call budget, 6 parallel, 120 s per call, kills the child at plan time + 5 s). src/api/knowledge_agent.rs: six read-only primitives (context.now/getDateTimeInfo/onedrive/currentList, files.find, files.read) scoped to the signed-in user's own OneDrive library (other webs, lists, hosts, drives and paths refused), Teams' result and progress shapes. OdspCopilotPane: page context read from the chat page itself (OneDrive's .aspx pages answer OST's bearer token with 401), chatConfig.isKnowledgeAgent, updateKnowledgeAgentState, registerRemoteTools (execute_plan only), request-tool-invocation -> backend odspKaRun -> progress + completeToolInvocation. Harness --ka-test.
- Tests: knowledge_agent 9 (lib), ka_sandbox 13 (desktop) incl. the filter killing socket/open/exec with SIGSYS, no inherited env/fds, limits, a silent child killed at the deadline, unannounced/writes refused.
- Live (linuxlt, ost-test1, 2026-11-29): the pane turns the agent on from the page context (page true, 3 tool URLs), sends the state, registers execute_plan; Copilot answered "Find my files whose names start with ost- and tell me what ost-share-test.txt says" correctly in knowledge-agent mode ("Reasoning completed in 7 steps": 58 files, the file's text). That run did not send request-tool-invocation to the host (Copilot used its server tools), so execute_plan through OST's sandbox was not exercised live yet: AC #2 stays open.

- Live 2 (linuxlt, 2026-11-29): "Read ost-share-test.txt and ost-attachment-test.txt … count the words … using a plan": Copilot planned ("Reasoning completed in 5 steps"), read both files and counted (10 and 9 words), again without a request-tool-invocation to the host. Why: the chat page (chunk 144) merges a server tool catalog over the host's tools and, with `preferServerToolsOnNameCollision` (on unless a kill switch is set), the server's own execute_plan replaces the client one ("Server-tool catalog replaced client tool"), so plans run on Microsoft's side. Whether Teams desktop also gets server-side plans today wasn't checked: winpc's Teams was busy with another agent's meeting test.
- Built so far for AC #2: the sandbox, protocol, progress and completeToolInvocation are built and tested; only the live host-side execute_plan run (and its side-by-side with Teams) is missing.
- Codex review: call records keep previews only (inputs capped at 1 MiB, outputs previewed); files.find says truncated when a listing or search stopped early; answers stream back to the VM as each call finishes (Promise.race test) and an answer over 8 MiB becomes OUTPUT_TOO_LARGE; the child drops waiting promise functions before the VM is freed. Coordinator: tests for NO_NEW_PRIVS + filter on every thread (/proc task status), the arch check first in the BPF, and i386 (int 0x80) and x32 calls killed.

- AC #2 settled (t379b, 2026-11-30). Teams does run Copilot's plans in its host:
  - Teams desktop on testpc1 (ost-test1, MSTeams 26304; WebView2 debugging for the run, then restarted without it) and Teams web (own headless Chrome on linuxlt): My files ▸ Copilot ▸ Ask a question, "Find my files whose names start with ost- and tell me what ost-share-test.txt says, then count the words in it." Both log `[KA-ToolInvoke] chatodsp → HOST: sending request-tool-invocation for execute_plan` and `HOST: execute_plan … completed` (desktop two plans, 1327 and 429 ms; web one, 1521 ms). So whatever the chat page merges from the server tool catalog (preferServerToolsOnNameCollision is on: its kill switch 007093bb… isn't in the page context's killSwitches), it does not take execute_plan's place for this tenant and build.
  - Teams' messages captured in its host (MessagePort hook, Teams web): registerRemoteTools puts execute_plan and 118 other knowledge agent tools in `registeredToolSchemaJSONStrings` (AugLoop-registered; 2003 `_publishActiveToolSnapshot`), publish_page in toolSchemaJSONStrings, resolve_data_ref in noOrchestration. The plan (args {code, data, context, items, lists}) called files.find and files.read; host pre-calls lists.discover and lists.getItems (callId index -1); completion {result, sourceAttributions (12), progressExecutionId, primitiveCalls (with outcome), codeExecutionMs, totalDurationMs}.
- Why OST never got request-tool-invocation: two differences, both fixed.
  1. OST registered execute_plan in `toolSchemaJSONStrings` (the host's own tools). With a signed-in page (old default profile, page true) Copilot still never called it (2026-11-29 runs). Now in `registeredToolSchemaJSONStrings`, as Teams.
  2. A fresh OST web profile has no SharePoint cookie, so chat.aspx came signed out: `isKnowledgeAgentEnabled: false`, the agent off (the prefetch's own refresh fails). Teams' frames carry `SPOIDCRL` (seen in Teams web's cookie jar for both SharePoint hosts). The pane now signs its profile in to your OneDrive's host first (`/_api/SP.OAuth.NativeClient/Authenticate` with OST's SharePoint token, isolated world, never logged); the chat page then has your page context (page true).
- Completion like Teams': sourceAttributions (module 12108: a find's first 10 items then the library; each file read; deduped by id; at most 20; Teams' type/referenceType map and `?web=1&EntityRepresentationId=` links), per-call `outcome` (2097 gQ), `progressExecutionId` `cm-{conversation}-{n}`; files.find's uniqueId now `{GUID}` upper case as Teams'.
- Live OST (linuxlt, ost-test1 in a fresh profile, harness --ka-test, same question): "OneDrive sign-in ok", "knowledge agent on (page true)", request-tool-invocation → execute_plan run in OST's sandbox (files.find, files.read) → completeToolInvocation; Copilot's answer as Teams' (9 files, the file's text, 11 words).
- Not in OST (documented in docs/spec/onedrive-rows.md): plan reuse handles (`<plan_reuse>`, load/save), the host's context pre-calls (lists.discover/getItems), Teams' other 118 tools.

- Side by side (OST on linuxlt beside Teams web, same question, messenger captured on both sides): request-tool-invocation {toolName, toolId, conversationId, argsJSONString {code, data, context, items, lists}}; codeModePrimitiveProgress started/finished per call with the same fields (callId `path:n:startedAt`); completeToolInvocation resultJSON with the same keys (result {success, outcome, output, dataProvenance, toolCallsMade}, sourceAttributions, progressExecutionId, primitiveCalls with outcome, codeExecutionMs, totalDurationMs), and citations with Teams' fields and link form. Copilot gave the same answer in both (9 files, the file's text, 11 words); OST's answer now shows citation chips.
- Found on the way: Graph's search results carry no eTag or parent path, so OST's files.find gave subfolder hits a root path and no uniqueId. Now the id comes from sharepointIds and the path from the item's webUrl.
- Tests: knowledge_agent 11 (GitHub Actions agent build), including citations_as_teams and the search-hit rows.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OneDrive's Copilot pane now hosts the knowledge agent as Teams does: Copilot's execute_plan plans run in OST's QuickJS sandbox, with Teams' progress and completion messages.

Found (Teams desktop on testpc1 and Teams web, ost-test1, 2026-11-30):
- Teams' host gets request-tool-invocation(execute_plan) and runs the plan. Server tools don't take its place.
- OST got nothing for two reasons:
  - It registered execute_plan as one of the host's own tools (toolSchemaJSONStrings). Teams uses registeredToolSchemaJSONStrings.
  - Its fresh web profile loaded chat.aspx signed out (isKnowledgeAgentEnabled false). Teams' frames carry an SPOIDCRL cookie.

Changes:
- OdspCopilotPane.qml:
  - execute_plan is registered as Teams registers it.
  - The pane signs its profile in to your OneDrive's host (SP.OAuth.NativeClient/Authenticate with OST's SharePoint token, isolated world, never logged) before it frames chat.aspx.
  - Each run carries the conversation id.
- knowledge_agent.rs / backend.rs:
  - Teams' citations (sourceAttributions, from OneDrive module 12108).
  - Per-call outcome and progressExecutionId.
  - files.find gives Teams' {GUID} ids, and search hits get their real path and id (from webUrl and sharepointIds).
- Spec (docs/spec/onedrive-rows.md) records the measured protocol and what remains.

Live: OST on linuxlt beside Teams web, same question. OST's sandbox ran the plan (files.find, files.read) with the same message keys, and Copilot gave the same answer with citations.

Not in OST: plan reuse (<plan_reuse>, load/save), Teams' context pre-calls (lists.discover/getItems) and its other 118 tools.

Tests: knowledge_agent unit tests (11) on GitHub Actions.
<!-- SECTION:FINAL_SUMMARY:END -->
