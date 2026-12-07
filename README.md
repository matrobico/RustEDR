# Introduction 
This project is my attempt at learning how to code in Rust and learn more about Windows internals
and EDRs. The long-term goal is to develop RustEDR into an educational
endpoint security research platform covering detection engineering, malware
analysis, security research, and applied AI security. Rust remains the primary
language; Python can be introduced for machine learning experiments later.

Think of an EDR as several layers (a simplified conceptual model):

```text
+------------------------------------------+
| Cloud backend                            |
| Detection logic                          |
| Threat intelligence                      |
+------------------------------------------+
| User-mode service / agent                |
| Correlation                              |
| Rules                                    |
| Local storage                            |
+------------------------------------------+
| Telemetry sources                        |
| ETW                                      |
| Windows APIs                             |
| Event Logs                               |
+------------------------------------------+
| Kernel driver (optional for some data)   |
| Process callbacks                        |
| File callbacks                           |
| Network callbacks                        |
+------------------------------------------+
| Windows kernel                           |
+------------------------------------------+

```

This project will initially start with just:

```text
+------------------------------------------+
| User-mode service                        |
| Collect telemetry                        |
| Correlate events                         |
| Detect suspicious behavior               |
+------------------------------------------+
```

# RustEDR Project Playbook

> This README captures the project roadmap we discussed for building a
> small educational Endpoint Detection and Response (EDR) agent in Rust.
> The objective is to learn Rust, Windows internals, telemetry
> collection, and detection engineering through incremental milestones
> rather than trying to build a production EDR from day one. Later phases
> extend the project into reproducible security research and AI security.
> Phases 0--10 form the core roadmap; phases 11--18 are optional extensions,
> not prerequisites for completing the initial project.

## Core Principles

1.  Each milestone should produce something usable.
2.  Don't move to the next milestone until the current one works.
3.  Learn only the Rust concepts needed for the current milestone.
4.  Use AI as a tutor and reviewer---not as the primary author.
5.  Commit every working milestone to Git.
6.  End every session by writing the next concrete task.
7.  Avoid scope creep (GUI, cloud backend, drivers, ML) in the core roadmap.
8.  Test each collector, detection, and correlation feature as it is built.
9.  Prefer understanding over feature completion. Ask AI for hints before
    asking for implementation help.
10. Keep experiments small and reproducible; document limitations as well as results.
11. Use isolated, authorized lab systems and synthetic or public test data.
    Keep the project independent of proprietary employer code, telemetry,
    detections, and internal tools.
12. Treat the roadmap as a direction, not a deadline.

------------------------------------------------------------------------

# Phase 0 -- Rust Foundations

## Milestone 0

Build a simple CLI supporting:

-   `rustedr hello`
-   `rustedr version`
-   `rustedr --help`

Learn:

-   cargo
-   functions
-   Result
-   basic modules
-   command-line parsing

Done when:

-   builds successfully
-   handles invalid input gracefully
-   you understand every line
-   first Git tag created

------------------------------------------------------------------------

# Phase 1 -- Endpoint Event Model

## Milestone 1

Create a `ProcessEvent` struct containing fields such as:

-   timestamp
-   pid
-   parent_pid
-   image_name

Generate fake events and write them as JSON Lines (`events.jsonl`).

Learn:

-   structs
-   impl
-   ownership
-   borrowing
-   Vec
-   serialization
-   unit tests

Add a schema version and event type to the serialized records. Test JSON
round trips and invalid input. Keep the event model platform-independent.

------------------------------------------------------------------------

# Phase 2 -- Windows Process Enumeration

## Milestone 2

Use the Windows Tool Help APIs to enumerate running processes.

Learn:

-   CreateToolhelp32Snapshot
-   Process32First
-   Process32Next
-   PROCESSENTRY32
-   unsafe
-   Windows handles

Output:

-   PID
-   Parent PID
-   Image name

Keep unsafe Windows code isolated inside a small module. Ensure handles
are closed correctly and document the safety assumptions of each wrapper.

Research question: What process information can an unprivileged collector
access, and what changes with additional permissions?

------------------------------------------------------------------------

## Milestone 3

Enrich each process with:

-   executable path
-   username
-   session ID
-   creation time
-   command line (when available through a supported collection method)

Represent process identity using PID and creation time where available.
Do not assume that a PID uniquely identifies a process over time. Record
unavailable fields explicitly rather than inventing values. If command-line
collection is not practical yet, defer live command-line rules until ETW or
another suitable source is available; test them with synthetic events first.

Handle access-denied conditions gracefully instead of failing.

------------------------------------------------------------------------

# Phase 3 -- Monitoring

## Milestone 4

Take periodic process snapshots and compare them.

Generate:

-   PROCESS_START
-   PROCESS_STOP

Learn:

-   HashMap
-   state
-   comparison
-   loops

Document that snapshot-derived starts and stops are inferred observations,
not exact event timestamps. Short-lived processes can be missed, and PID
reuse can cause incorrect comparisons.

Research question: How does the polling interval affect coverage and cost?

------------------------------------------------------------------------

## Milestone 5

Create an event pipeline:

Collector → Event → Sink

Implement:

-   ConsoleSink
-   JsonFileSink

Test the pipeline using synthetic events. Keep collectors independent of
storage and detection logic so recorded events can be replayed later.

------------------------------------------------------------------------

# Phase 4 -- Detection

## Milestone 6

Create simple rules, for example:

-   Office spawning PowerShell
-   Encoded PowerShell
-   Temp directory execution

Represent detections separately from telemetry.

Add positive and negative test cases for each rule and record its relevant
MITRE ATT&CK technique where applicable. Use synthetic inputs for fields
that the live collector does not yet provide.

------------------------------------------------------------------------

## Milestone 7

Move rules into configuration files.

Support simple matching such as:

-   image equals
-   parent equals
-   command line contains

Validate rule configuration and document how missing fields are handled.
Do not attempt full Sigma compatibility initially.

------------------------------------------------------------------------

# Phase 5 -- Additional Telemetry

## Milestone 8

Enumerate loaded DLLs/modules.

Learn about:

-   DLL loading
-   search order
-   module paths

------------------------------------------------------------------------

## Milestone 9

Collect network connections.

Track:

-   local endpoint
-   remote endpoint
-   PID
-   process

------------------------------------------------------------------------

## Optional extension

Add file and registry event collection using suitable Windows event sources
when available. Enrich executable records with hashes and basic metadata.

Learn:

-   file and registry event semantics
-   collection permissions and coverage limitations
-   network connection attribution and snapshot limitations

------------------------------------------------------------------------

# Phase 6 -- Correlation

## Milestone 10

Build a process tree.

Example:

Explorer └── cmd └── PowerShell └── whoami

Handle PID reuse, missing parents, and out-of-order events. Test process
tree reconstruction using recorded and synthetic events.

------------------------------------------------------------------------

## Milestone 11

Implement sequence detections such as:

Office → PowerShell → Network

Learn:

-   time windows
-   event ordering
-   correlation state and expiration
-   missing events and ambiguous relationships

Test both matching and non-matching sequences.

------------------------------------------------------------------------

# Phase 7 -- ETW

## Milestone 12

Build a separate ETW experiment.

Learn:

Provider → Session → Consumer

Keep ETW separate until polling works.

## Milestone 12 extension

Integrate a working ETW collector into the existing pipeline.

Learn:

-   event schemas and decoding
-   session lifecycle and permissions
-   buffering and lost events

Compare polling and ETW using a repeatable workload. Measure observed
process starts, detection latency, CPU usage, and event loss. Document
which events each source can and cannot provide.

------------------------------------------------------------------------

# Phase 8 -- Agent

## Milestone 13

Run collectors concurrently using threads and channels.

Learn:

-   bounded queues and backpressure
-   thread ownership and synchronization
-   graceful shutdown
-   error propagation and resource consumption

------------------------------------------------------------------------

## Milestone 14

Run the collector as a Windows Service.

Learn about service lifecycle, permissions, configuration, and clean
shutdown. Keep the CLI mode available for development and testing.

------------------------------------------------------------------------

# Phase 9 -- Investigation

## Milestone 15

Implement querying.

Examples:

-   query by PID
-   query by image
-   query by severity

Add SQLite storage when JSON Lines is no longer sufficient. Support event
replay through the detection engine for repeatable investigations and tests.

------------------------------------------------------------------------

## Milestone 16

Improve reliability.

Add:

-   log rotation
-   health events
-   dropped event counters
-   configuration validation
-   storage retention limits
-   CPU and memory usage measurements

------------------------------------------------------------------------

# Phase 10 -- Lab Testing

Create harmless behavioral simulators:

-   temp execution
-   DLL loading
-   encoded PowerShell
-   parent-child process chains

Observe them using your own EDR and write detections.

## Milestone 17

Create a repeatable lab test suite with known expected events and alerts.
Use benign workloads in an isolated Windows VM; live malware is not required.

Measure:

-   telemetry coverage and missed events
-   detection latency
-   false positives and false negatives on labeled test cases
-   CPU and memory consumption

Record the workload, configuration, expected results, actual results, and
limitations so experiments can be repeated.

------------------------------------------------------------------------

# Phase 11 -- Executable and Malware Analysis

## Milestone 18

Build a standalone executable inspection tool for benign PE files.

Learn:

-   PE headers, sections, and imports
-   binary parsing and bounds checking
-   file hashes and entropy

## Milestone 19

Integrate YARA scanning and executable metadata into endpoint events.
Use harmless test files and rules to validate the integration. Treat hashes
and entropy as evidence, not proof that a file is malicious.

------------------------------------------------------------------------

# Phase 12 -- Advanced Windows Internals (Optional)

## Milestone 20

Study the boundaries between user mode and kernel mode.

Learn:

-   Windows objects and handles
-   process and thread permissions
-   kernel telemetry and driver architecture
-   sensor trust boundaries

## Milestone 21 (optional)

Explore a minimal educational driver in a disposable Windows VM using
supported development and testing tools. Keep this separate from the core
agent. Driver development is not required for the AI security phases.

------------------------------------------------------------------------

# Phase 13 -- Response

## Milestone 22

Add controlled response capabilities for lab-owned test processes and files.

Implement:

-   dry-run response policies
-   explicit approval for process termination or file quarantine
-   process identity validation before acting
-   reversible quarantine and response audit logs
-   investigation artifact collection

Keep response disabled by default and test only against disposable lab assets.

------------------------------------------------------------------------

# Phase 14 -- Security Research and Benchmarking

## Milestone 23

Turn earlier lab experiments into reproducible research studies.

Examples:

-   compare polling and ETW telemetry coverage
-   evaluate detection latency and resource consumption
-   measure false positives and false negatives on labeled workloads
-   study sensor reliability, permissions, and trust boundaries

For each experiment, write down a research question, hypothesis, methodology,
results, and limitations. Preserve test fixtures and configuration where safe.

------------------------------------------------------------------------

# Phase 15 -- Machine Learning Fundamentals

## Milestone 24

Export normalized telemetry into a labeled dataset for Python experiments.

Learn:

-   Python and scikit-learn
-   feature extraction from endpoint events
-   basic statistics and supervised learning
-   training, validation, and test splits
-   data leakage and class imbalance

## Milestone 25

Train a simple classifier and explore anomaly detection. Compare results
against the existing rule engine on the same held-out workloads.

Measure:

-   precision, recall, and F1 score
-   false-positive rate and detection latency
-   performance on unfamiliar workloads

Only integrate a model into the Rust agent if the experiment demonstrates
value. Python experiments can remain separate from the main application.

------------------------------------------------------------------------

# Phase 16 -- Adversarial Machine Learning

## Milestone 26

Study the robustness of your own experimental detection models using
synthetic or authorized datasets.

Learn:

-   distribution shift and model uncertainty
-   effects of corrupted training data
-   robustness evaluation and defensive mitigations

Compare clean and perturbed datasets with a fixed evaluation methodology.
Document failure modes and whether mitigations improve robustness.

------------------------------------------------------------------------

# Phase 17 -- AI Agent Security

## Milestone 27

Build a simple instrumented AI agent in a sandbox with restricted access
to test files and tools. Start with a mock agent if needed.

Collect:

-   tool calls and outcomes
-   session and request identifiers
-   declared permissions and policy decisions
-   related endpoint process, file, and network events

Avoid recording secrets or sensitive prompt contents unnecessarily.

## Milestone 28

Correlate application-level agent telemetry with endpoint telemetry.
Evaluate harmless prompt-injection test cases and unauthorized actions
against synthetic resources.

Research questions:

-   Can endpoint telemetry reveal the consequences of compromised agent behavior?
-   Does combining application and OS events improve detection accuracy?
-   How do deterministic permission checks compare with model-based guardrails?

Measure policy violations, detection coverage, and false positives. Keep
permission enforcement independent of model judgments. Endpoint telemetry
alone cannot establish an agent's intent or reliably identify prompt injection.

------------------------------------------------------------------------

# Phase 18 -- Linux and Cloud Security (Optional)

## Milestone 29

Explore a separate Linux collector, optionally using Rust and eBPF.
Reuse the event schema where practical and study container telemetry.

## Milestone 30

Build a small centralized telemetry backend in a private lab environment.

Learn:

-   authenticated and encrypted sensor communication
-   ingestion and storage
-   container and cloud workload identity
-   access controls and telemetry integrity

This phase is an optional specialization, not a requirement for RustEDR.

------------------------------------------------------------------------

# Long-Term Roadmap

-   Phases 0--3: Rust programming and systems foundations.
-   Phases 4--10: Endpoint telemetry and detection engineering.
-   Phases 11--14: Advanced security engineering and research.
-   Phases 15--17: Machine learning and applied AI security research.
-   Phase 18: Optional Linux, container, and cloud security.

Complete the core milestones incrementally. Later branches can be pursued
in a different order according to your interests and prerequisites. AI
agent security does not require kernel drivers or a trained ML classifier.
The project is not intended to cover all of AI security research; deeper
model research will require separate study of mathematics and model internals.

------------------------------------------------------------------------

# Recommended Development Workflow

For every coding session:

1.  Define one concrete goal.
2.  Keep notes on:
    -   expected behavior
    -   actual behavior
    -   lessons learned
    -   remaining questions
3.  End with the next task already written down.
4.  Commit working code.
5.  Add or update tests and document known limitations.

For every completed milestone, check that:

-   the implementation works and handles expected failures
-   you can explain the implementation and underlying concepts without AI
-   relevant tests pass
-   findings, limitations, and the next task are recorded

For research experiments, also record the hypothesis, environment, workload,
measurements, and conclusions. Maintain a learning log and keep experimental
code separate until it is ready to integrate.

------------------------------------------------------------------------

# Four Week Starter Plan

## Week 1

-   Rust CLI
-   README
-   Git
-   learning log

## Week 2

-   ProcessEvent
-   JSON serialization
-   unit tests

## Week 3

-   Windows crate
-   first process enumeration

## Week 4

-   enumerate every process
-   document how it works
-   clean error handling

------------------------------------------------------------------------

# First Assignment

Implement:

-   `rustedr hello`
-   `rustedr version`
-   `rustedr generate-test-events --count 5`

The project is complete one milestone at a time. The objective is not to
build a commercial EDR---it is to become a stronger programmer while
deepening understanding of Windows internals, endpoint telemetry, and
detection engineering.

The later research phases are extensions of these foundations, not reasons
to delay starting the first assignment.
