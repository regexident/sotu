# Events, Run-to-Completion and Transition Selection

This file holds the UML rules about the dispatch of events, run-to-completion, conflicts, priorities, and the selection and execution of transitions. Each requirement ends with its source in OMG UML 2.5.1.

### Initialization ends at a wait point

uml[sm.evt.initialization-wait-point]
Upon creation, a StateMachine performs its initialization. During initialization it executes an initial compound transition prompted by the creation, after which it enters a wait point. For StateMachine Behaviors, a wait point is represented by a stable state configuration.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### A wait point persists until an Event is dispatched

uml[sm.evt.wait-point-persists]
A StateMachine remains at a wait point until an Event stored in its event pool is dispatched. The dispatched Event is evaluated. If it matches a valid Trigger of the StateMachine and at least one enabled Transition can be triggered by that Event occurrence, a single StateMachine step is executed. A step executes a compound transition and terminates on a stable state configuration, which is the next wait point. The cycle of dispatch and step repeats until the StateMachine completes its Behavior or is asynchronously terminated by some external agent.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Completion events take priority over the event pool

uml[sm.evt.completion-event-priority]
Completion events have priority and are dispatched ahead of any pending Event occurrences in the event pool. This is stated in a normative NOTE of the subclause, and it restates the completion event behavior defined for completion transitions. Rule `sm.trans.completion-dispatch-priority` states the same priority.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Event occurrences are processed one at a time

uml[sm.evt.one-occurrence-at-a-time]
Event occurrences are detected, dispatched, and processed by the StateMachine execution one at a time.
Variation point: the order in which pending Event occurrences are dispatched is left undefined by the specification, so an implementation may use any scheduling algorithm for the event pool, subject to the one-at-a-time and run-to-completion rules.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### No dispatch while the previous occurrence is in progress

uml[sm.evt.no-dispatch-while-busy]
Run-to-completion means that, in the absence of exceptions or asynchronous destruction of the context Classifier object or of the StateMachine execution, a pending Event occurrence is dispatched only after the processing of the previous occurrence is completed and a stable state configuration has been reached. An Event occurrence must never be dispatched while the StateMachine execution is busy processing the previous one. The specification states that this paradigm was chosen to avoid concurrency conflicts that arise when a StateMachine responds to multiple concurrent or overlapping events.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Run-to-completion does not forbid interruption of the thread

uml[sm.evt.interruption-permitted]
The implementation note states that run-to-completion does not mean an executing StateMachine cannot be interrupted. In an implementation, a thread executing a StateMachine step may be suspended so that higher-priority threads can run. Once the thread is scheduled again, it may resume and complete its event processing. The run-to-completion guarantee concerns the observable ordering of event processing, so a suspended step must still complete before the next Event occurrence is dispatched.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 317 (IMPLEMENTATION NOTE).

### Discard of occurrences with no enabled transition

uml[sm.evt.discard-unmatched-event]
When an Event occurrence is dispatched and no Transition is enabled, the occurrence is discarded and the run-to-completion step completes trivially, unless the Event type appears in the `deferrableTriggers` list of any State in the active state configuration. In the deferrable case the occurrence is not discarded. Rule `sm.evt.deferred-triggers` defines its treatment.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### At most one Transition per bottom-level Region

uml[sm.evt.one-transition-per-region]
Each orthogonal Region in the active state configuration that contains no nested orthogonal Regions (a "bottom-level" Region) can fire at most one Transition as a result of the current Event occurrence.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Event occurrence fully consumed after all Regions finish

uml[sm.evt.occurrence-fully-consumed]
When all orthogonal Regions have finished executing their Transitions, the current Event occurrence is fully consumed, and the run-to-completion step is completed.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Only one enabled Transition executes per Region

uml[sm.evt.one-enabled-transition-fires]
Multiple mutually exclusive Transitions in a given Region may be enabled for firing by the same Event occurrence. In that case only one of them is selected and executed. The Transition selection algorithm described in `sm.evt.selection-conditions` determines which one.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Implementation options for run-to-completion

uml[sm.evt.run-to-completion-options]
Run-to-completion may be implemented in various ways. For active Classes, it may be realized by an event loop running in its own thread that reads Event occurrences from an event pool. For passive Classes, it may be implemented using a monitor.
Variation point: the realization of run-to-completion is open. The specification names an event loop in a dedicated thread for active Classes and a monitor for passive Classes as examples, and any realization that preserves the rule in `sm.evt.no-dispatch-while-busy` is permitted.
Removed from the UML text: the reference to the rule about the synchronous invocation that extends the step, which is not a requirement.
Source: OMG UML 2.5.1, 14.2.3.9.1, p. 316.

### Conditions for an enabled Transition

uml[sm.evt.enabled-transition-conditions]
A Transition is enabled if and only if all three of the following hold. First, all of its source States are in the active state configuration. Second, at least one of its triggers has an Event that is matched by the Event type of the dispatched Event occurrence. Third, there exists at least one full path from the source state configuration to either the target state configuration or a dynamic choice Pseudostate in which all guard conditions are true. Transitions without guards are treated as if their guards are always true.
Source: OMG UML 2.5.1, 14.2.3.9.2, p. 317.

### Definition of conflict

uml[sm.evt.conflict-definition]
Two Transitions conflict if the intersection of the set of States they exit is non-empty. In other words, two Transitions conflict if they both exit the same State.
Removed from the UML text: the sentence about Transitions in mutually orthogonal Regions and the sentence that refers to it. The orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.9.3, p. 317.

### Internal Transitions conflict only with exiting Transitions

uml[sm.evt.internal-transition-conflicts]
An internal Transition in a State conflicts only with Transitions that cause an exit from that State.
Source: OMG UML 2.5.1, 14.2.3.9.3, p. 317.

### Firing priority is a partial order by state hierarchy

uml[sm.evt.priority-partial-order]
In situations where Transitions conflict, the selection of which Transitions fire is based in part on an implicit priority. These priorities resolve some but not all Transition conflicts, because they define only a partial ordering. The priority of conflicting Transitions is based on their relative position in the state hierarchy. A Transition originating from a substate has higher priority than a conflicting Transition originating from any of its containing States.
Source: OMG UML 2.5.1, 14.2.3.9.4, p. 317.

### Priority of a Transition is determined by its source State

uml[sm.evt.priority-by-source-state]
The priority of a Transition is defined by its source State. The priority of Transitions chained in a compound transition is defined by the Transition whose source State is the most deeply nested.
Source: OMG UML 2.5.1, 14.2.3.9.4, p. 317.

### Priority comparison rule

uml[sm.evt.priority-comparison]
Let t1 be a Transition whose source State is s1, and let t2 be a Transition whose source State is s2. If s1 is a direct or indirect nested substate of s2, then t1 has higher priority than t2. If s1 and s2 are not in the same state configuration, then there is no priority difference between t1 and t2.
Source: OMG UML 2.5.1, 14.2.3.9.4, p. 317.

### Transition selection set

uml[sm.evt.selection-set]
The set of Transitions that will fire is the set of Transitions in the Regions of the current state configuration that satisfy all three of the following conditions. First, all Transitions in the set are enabled. Second, there are no conflicting Transitions within the set. Third, there is no Transition outside the set that has higher priority than a Transition in the set, so that enabled Transitions with the highest priorities are in the set while conflicting Transitions with lower priorities are left out.
Variation point: the specification says the selection may be implemented by a greedy algorithm, but any algorithm that produces a set satisfying the three conditions above is permitted.
Source: OMG UML 2.5.1, 14.2.3.9.5, pp. 317 to 318.

### Greedy traversal of the state configuration

uml[sm.evt.greedy-traversal]
The specification describes a greedy selection algorithm based on a straightforward traversal of the active state configuration. States in the active state configuration are traversed starting with the innermost nested simple States and working outward. For each State at a given level, all originating Transitions are evaluated to determine whether they are enabled. This traversal guarantees that the priority principle is not violated.
Source: OMG UML 2.5.1, 14.2.3.9.5, p. 318.

### Selection by the three conditions

uml[sm.evt.selection-conditions]
Transition selection is defined by the conditions in `sm.evt.selection-set`, and `sm.evt.greedy-traversal` describes one way to realize them. Implementations must satisfy the three conditions of `sm.evt.selection-set` and must not fire a Transition that is excluded from that set by a conflict or a higher-priority Transition.
Removed from the UML text: the reference to the rule about the resolution of conflicts across orthogonal States, which is not a requirement. The orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.9.5, pp. 317 to 318.

### Kinds of Transition that exit and enter States

uml[sm.evt.main-source-and-target]
Every Transition, except internal and local Transitions, causes exiting of a source State and entering of a target State. The two States involved, which may be composite, are designated the main source and the main target of the Transition, respectively. The main source is a direct substate of the Region that contains the source States. The main target is a direct substate of the Region that contains the target States.
A Transition from one Region to another in the same immediate enclosing composite State is not allowed.
Source: OMG UML 2.5.1, 14.2.3.9.6, p. 318.

### Ordered steps of Transition execution

uml[sm.evt.execution-step-order]
Once a Transition is enabled and is selected to fire, the following three steps are carried out in order. Step 1 exits, starting with the main source State, the States that contain the main source State. Step 2 executes the effect Behavior of the Transition. Step 3 enters the configuration of States that contains the main target State. `sm.evt.exit-to-common-ancestor`, `sm.evt.effect-at-common-ancestor` and `sm.evt.enter-below-common-ancestor` give the detailed rules for each step.
Source: OMG UML 2.5.1, 14.2.3.9.6, p. 318.

### Step 1: exit toward the least common ancestor

uml[sm.evt.exit-to-common-ancestor]
Starting with the main source State, the States that contain the main source State are exited according to the rules of State exit, or of composite State exit if the main source State is nested, as described for State exit elsewhere in the specification. The series of State exits continues until the first Region that contains, directly or indirectly, both the main source and the main target States is reached. That Region is called the least common ancestor of the main source and main target States.
Source: OMG UML 2.5.1, 14.2.3.9.6, p. 318.

### Step 2: effect executed at the least common ancestor

uml[sm.evt.effect-at-common-ancestor]
When the least common ancestor is reached, the effect Behavior of the Transition is executed. The effect connects the sub-configuration of source States to the sub-configuration of target States. A sub-configuration here means the subset of a full state configuration that is contained within the least common ancestor Region.
Source: OMG UML 2.5.1, 14.2.3.9.6, p. 318.

### Step 3: entry from the outermost State below the least common ancestor

uml[sm.evt.enter-below-common-ancestor]
The configuration of States that contain the main target State is entered, starting with the outermost State in the least common ancestor Region that contains the main target State. The execution of entry Behaviors follows the rules of State entry, or of composite State entry, described for State entry elsewhere in the specification.
Source: OMG UML 2.5.1, 14.2.3.9.6, p. 318.

### Deferred triggers

uml[sm.evt.deferred-triggers]
A deferrable trigger is listed within a State, followed by a slash and the label "defer". Such a trigger lists Event types whose occurrences are deferred while that State is active. The specification gives the example of a "request" Event that is deferred in States "Initializing" and "Primed". The "request" Event is handled once the "Operational" State is reached. The semantic consequence stated in `sm.evt.discard-unmatched-event` is that an Event occurrence whose type appears in the `deferrableTriggers` list of an active State is not discarded when no Transition is enabled for it.
Variation point: the specification does not spell out the storage of deferred Event occurrences or the order in which they are re-dispatched after a State that defers them is exited. Those details are left to the implementation, provided that a deferred occurrence is handled once a State configuration is reached in which its type is no longer deferred.
Source: OMG UML 2.5.1, 14.2.4.8.6, p. 333; 14.2.3.9.1, p. 316.
