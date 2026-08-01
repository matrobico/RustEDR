# Introduction 
This project is my attempt at learning how to code in Rust and learn more about Windows internals
and EDRs. 

Think of an EDR as serveral layers:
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

This project will initially start with just:
+------------------------------------------+
| User-mode service                        |
| Collect telemetry                        |
| Correlate events                         |
| Detect suspicious behavior               |
+------------------------------------------+


# RustEDR Project Playbook

> This README captures the project roadmap we discussed for building a
> small educational Endpoint Detection and Response (EDR) agent in Rust.
> The objective is to learn Rust, Windows internals, telemetry
> collection, and detection engineering through incremental milestones
> rather than trying to build a production EDR from day one.

## Core Principles

1.  Each milestone should produce something usable.
2.  Don't move to the next milestone until the current one works.
3.  Learn only the Rust concepts needed for the current milestone.
4.  Use AI as a tutor and reviewer---not as the primary author.
5.  Commit every working milestone to Git.
6.  End every session by writing the next concrete task.
7.  Avoid scope creep (GUI, cloud backend, drivers, ML).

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

Keep unsafe Windows code isolated inside a small module.

------------------------------------------------------------------------

## Milestone 3

Enrich each process with:

-   executable path
-   username
-   session ID
-   creation time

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

------------------------------------------------------------------------

## Milestone 5

Create an event pipeline:

Collector → Event → Sink

Implement:

-   ConsoleSink
-   JsonFileSink

------------------------------------------------------------------------

# Phase 4 -- Detection

## Milestone 6

Create simple rules, for example:

-   Office spawning PowerShell
-   Encoded PowerShell
-   Temp directory execution

Represent detections separately from telemetry.

------------------------------------------------------------------------

## Milestone 7

Move rules into configuration files.

Support simple matching such as:

-   image equals
-   parent equals
-   command line contains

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

# Phase 6 -- Correlation

## Milestone 10

Build a process tree.

Example:

Explorer └── cmd └── PowerShell └── whoami

------------------------------------------------------------------------

## Milestone 11

Implement sequence detections such as:

Office → PowerShell → Network

------------------------------------------------------------------------

# Phase 7 -- ETW

## Milestone 12

Build a separate ETW experiment.

Learn:

Provider → Session → Consumer

Keep ETW separate until polling works.

------------------------------------------------------------------------

# Phase 8 -- Agent

## Milestone 13

Run collectors concurrently using threads and channels.

------------------------------------------------------------------------

## Milestone 14

Run the collector as a Windows Service.

------------------------------------------------------------------------

# Phase 9 -- Investigation

## Milestone 15

Implement querying.

Examples:

-   query by PID
-   query by image
-   query by severity

------------------------------------------------------------------------

## Milestone 16

Improve reliability.

Add:

-   log rotation
-   health events
-   dropped event counters
-   configuration validation

------------------------------------------------------------------------

# Phase 10 -- Lab Testing

Create harmless behavioral simulators:

-   temp execution
-   DLL loading
-   encoded PowerShell
-   parent-child process chains

Observe them using your own EDR and write detections.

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
