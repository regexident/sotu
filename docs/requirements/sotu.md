# Requirements of sotu

This file holds the requirements that the UML rules leave open or do not cover.

### Initial pseudostate is required

sotu[vp.initial-required]
A region without an initial pseudostate is ill formed. The machine and every composite state declare `initial`, and its absence is a compile-time error.
Source: OMG UML 2.5.1, 14.2.3.2, p. 307; 14.2.3.4.5, p. 310.

### Duration of a traversal

sotu[vp.traversal-duration]
A traversal takes time. In an awaitable machine a behavior may suspend, and no event is dispatched until the step has finished.
Source: OMG UML 2.5.1, 14.2.3.8, p. 314.

### Dispatch order of events

sotu[vp.dispatch-order]
The caller owns the event pool and chooses the dispatch order. One `handle` call dispatches one occurrence.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Run to completion of handle

sotu[vp.run-to-completion]
`handle` borrows the machine mutably and returns when a stable configuration or termination is reached.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Selection of transitions

sotu[vp.selection]
Selection is the greedy traversal from the active leaf outward.
Source: OMG UML 2.5.1, 14.2.3.9.5, p. 318.

### Storage of deferred occurrences

sotu[vp.deferred-storage]
A deferred occurrence is returned to the caller, and every response says whether the configuration may have changed, so that the caller can dispatch deferred occurrences again.
Source: OMG UML 2.5.1, 14.2.4.8.6, p. 333.

### Selection of branches

sotu[vp.branch-selection]
Junction and choice branches are selected by the user's function. Among several true conditions the first in source order wins.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313; 14.2.3.8.4, p. 315.

### Internal transition kind

sotu[am.internal-kind]
An internal transition is its own outcome and is not treated as a local transition.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### Default history entry

sotu[am.default-history]
The default history transition, or default entry without one, applies when the composite state was never active and when its region was last exited from a final state.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309.

### Entry behavior of internal and local transitions

sotu[am.entry-behavior]
An internal transition runs no entry behavior. A local transition runs the entry behavior of every state it enters.
Source: OMG UML 2.5.1, 14.2.3.4.3, p. 309.

### Final state as a state

sotu[am.final-state]
A final state is a state: a variant of the machine's `State` type.
Source: OMG UML 2.5.1, 14.2.3.3, p. 307.

### Regions of a submachine state

sotu[am.submachine-regions]
A submachine state owns no region of the parent.
Source: OMG UML 2.5.1, 14.2.3.4, p. 308.

### Exit point of a root machine

sotu[root.exit-point]
A root machine that reaches an exit point exits every active state innermost first, runs the transition's effect and terminates with that exit point.

### Terminate in a submachine

sotu[root.terminate]
Terminate inside a submachine at any depth terminates the root machine.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311 (macro-like insertion).

### Initialization of a machine

sotu[lifecycle.init]
A machine exists uninitialized until `init` runs its initial compound transition.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Resume at a configuration

sotu[lifecycle.resume]
A machine can be started at a given configuration without running any behavior.

### Rejection of events

sotu[lifecycle.rejection]
A terminated or poisoned machine rejects events and returns them.

### Reset of a machine

sotu[lifecycle.reset+1]
`reset` ends the current run, if there is one, and runs the initial compound transition. It runs no exit behavior.

### Poisoned machine

sotu[lifecycle.poison]
An awaitable step that does not finish leaves the machine poisoned.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316 (run-to-completion).

### End of a run

sotu[lifecycle.end]
A run ends when the top region completes, at an exit point of the root machine, at the terminate pseudostate, when a failure poisons the machine, when an awaitable step does not finish, and when `reset` starts the next run. At its end the machine drops its leaf, innermost first, and then every record of the machine and of its submachines.

### Error type of a machine

sotu[error.type]
A machine declares one error type. Every function that runs during a step may fail with an error that converts into it.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316 (run-to-completion holds "in the absence of exceptions").

### Failure during selection

sotu[error.selection]
A failure during selection returns the error and the event and leaves the configuration unchanged.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316 (run-to-completion holds "in the absence of exceptions").

### Failure of a completion function

sotu[error.completion]
A failing completion function returns its error, consumes the completion event and leaves the machine in the state it had entered.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316 (run-to-completion holds "in the absence of exceptions").

### Failure during execution

sotu[error.execution]
A failure during the execution of a transition stops the step at once and, without recovery, poisons the machine.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316 (run-to-completion holds "in the absence of exceptions").

### Recovery from a failure

sotu[error.recovery+1]
With a recovery function, a failure during execution drops the configuration without exit behaviors, innermost first, before the function runs. The machine then enters the target that the function returns, from the top region. The records of history and of submachines stay. A machine recovers at most once in a step. The caller still receives an error. If more than one failure occurs in a step, the caller receives the last error, and each earlier error went to a recovery function.

### Errors of a submachine

sotu[error.submachine+1]
A submachine's error converts into its parent's error type. The machine that selected the failing transition recovers. If it has no recovery function, or has already recovered in the step, the failure is a failure of the transition of its parent. If the recovery of a submachine ends at an exit point, the parent runs the continuation of the exit point and does not recover.

### State-local data

sotu[state.data+1]
State-local data exists exactly while its simple state is active or recorded. A record is a history slot or the record of a submachine. A leaf that a transition exits before a choice selects the end of the transition keeps its data until the transition enters its next leaf or ends.

### Distinct names of the states of a region

sotu[state.distinct-names]
Two states of one region have different names. A state and a composite state that have the same parent, or that both have no parent, have different names too. A violation is a compile-time error.
Source: OMG UML 2.5.1, 7.8.10.7, p. 51.

### History kind of a composite state

sotu[history.kind]
A composite state declares at most one history kind.
Source: OMG UML 2.5.1, 14.2.3.7, pp. 312 to 313 (restricts the UML rule).

### Records of history

sotu[history.record+3]
UML 2.5.1 leaves open when a composite state with history records its leaf. These rules resolve it:

- A transition that exits a composite state with history records the leaf directly after the exit behavior of the leaf. A leaf whose exit behavior fails is not recorded.
- A transition that can still end at an exit point or at a choice records every composite state with history that contains the leaf, also those that it does not leave later. The leaf no longer exists when the exit point or the choice is reached.
- A history target of the boundary composite state records that composite state.
- A restore empties the slot. If the restore enters a composite state below by default, it records the leaf of the slot again, because a choice or an exit point can leave the composite state with history before a new leaf is active. Nothing else records until the next exit.
- A transition to terminate and the completion of the top region record nothing. A configuration that a machine abandons without exit behaviors records nothing.
- A step that fails and recovers keeps the records that it made. The end of a run empties every slot, and `resume` starts with empty slots.

### Field of a submachine state

sotu[submachine.field+2]
Each submachine state names its own field of the parent. The field holds the submachine for the parent's whole life: its data, and its configuration and history while they exist.
Source: OMG UML 2.5.1, 14.2.3.4.7 (NOTE), p. 311.

### Record of a submachine

sotu[submachine.record+1]
A submachine records its leaf, with the state-local data of the leaf, when it stops being active through an exit: when its parent exits the submachine state, and when a transition of the submachine ends at an exit point. The exit behavior of the leaf has run before. A deep history of the parent that restores the submachine state enters the submachine at the recorded leaf, in the same way as a deep history entry of a composite state, and takes the record. Each other entry of the submachine state and the end of the run drop the record.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311, and 14.2.3.4.5, p. 310.

### Encapsulation of a submachine

sotu[submachine.encapsulation]
A parent stores no configuration, no history and no part of a transition of a submachine. It reaches the submachine only through the operations on the field.

### Events at a submachine boundary

sotu[submachine.events]
Events cross the boundary of a submachine state through an event map that the user can replace.

### Context of a submachine

sotu[submachine.context]
A submachine receives the parent's context or a value derived from it by a user function.

### Modes of a submachine

sotu[submachine.modes]
A blocking machine can be a submachine of an awaitable parent. The reverse is a compile-time error.

### Exit point continuation

sotu[submachine.continuation]
An exit point continuation maps each exit point of the submachine to one target of the parent. It reads no state, cannot fail and always continues.
Source: OMG UML 2.5.1, 14.2.3.4 (Encapsulated composite States), p. 311.

### Terminate after an exit point

sotu[submachine.exit-terminate]
A continuation whose target is terminate runs after the submachine and the submachine state exited. The machine exits no further state.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313.

### Ill-formed local transition

sotu[illformed.local]
A `LocalTransition` that a simple or submachine state answers, or whose target is not inside the answering composite state, is taken as an external transition.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### Ill-formed outcome of a completion

sotu[illformed.outcome+2]
`Handled`, `Defer` and `LocalTransition` from a completion function count as `Unhandled`.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 314.

### Platform without std and alloc

sotu[platform.no-std]
`sotu` needs neither `std` nor `alloc`.

### Platform without allocation

sotu[platform.no-alloc]
No machine operation allocates.

### Platform without unsafe code and trait objects

sotu[platform.safe]
The crates contain no `unsafe` code and no trait objects.
