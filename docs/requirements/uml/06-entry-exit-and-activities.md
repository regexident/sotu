# Entry and Exit Behaviors

This file holds the UML rules about the entry and exit of `State` elements and the order of their behaviors. Each requirement ends with its source in OMG UML 2.5.1.

### SM-ENTRY-001 Entry Behavior of a State

uml[sm.entry.001]
A State may have an associated entry Behavior. If defined, this Behavior is executed whenever the State is entered through an external Transition.
Source: OMG UML 2.5.1, 14.2.3.4.3, p. 309. Rulebook: SM-ENTRY-001.

### SM-ENTRY-002 Exit Behavior of a State

uml[sm.entry.002]
A State may have an associated exit Behavior. If defined, this Behavior is executed whenever the State is exited.
Source: OMG UML 2.5.1, 14.2.3.4.3, p. 309. Rulebook: SM-ENTRY-002.

### SM-ENTRY-006 Entry Behavior ordering relative to the incoming Transition

uml[sm.entry.006]
Regardless of the type of State or the manner in which it is entered, the entry Behavior of the State, if defined, is executed upon entry. It is executed only after any effect Behavior associated with the incoming Transition has completed.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 309 to 310. Rulebook: SM-ENTRY-006.

### SM-ENTRY-008 Entry of simple States

uml[sm.entry.008]
The general entry rules in SM-ENTRY-006 and SM-ENTRY-007 fully describe entry into a simple State. The alternatives in the following rules apply only to composite States.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-008.

### SM-ENTRY-009 Default entry of a composite State with a single Region

uml[sm.entry.009]
Default entry applies when a composite State is the direct target of a Transition, that is, when the Transition terminates on the outside edge of the composite State. After the entry Behavior of the composite State is executed, entry continues as follows. If an initial Pseudostate is defined in the Region, State entry continues from that Vertex through its outgoing Transition. This outgoing Transition is known as the default Transition of the State.
Variation point: If a composite State entered by default has no initial Pseudostate, the spec does not define a single behavior. The allowed options are to treat the model as ill formed, or to treat the composite State as a simple State and terminate the traversal on that State despite its internal parts.
Removed from the UML text: the forking of the doActivity Behavior execution. The doActivity Behaviors are not implemented.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-009.

### SM-ENTRY-010 Explicit entry of a composite State

uml[sm.entry.010]
Explicit entry applies when the incoming Transition, or a continuation of it, terminates on a directly contained substate of the composite State. That substate becomes active, and its entry Behavior is executed after the entry Behavior of the containing composite State. The same rule applies recursively when the Transition terminates on an indirect, deeply nested substate.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-010.

### SM-ENTRY-011 Shallow history entry

uml[sm.entry.011]
If the incoming Transition terminates on a shallowHistory Pseudostate of a Region of the composite State, the active substate becomes the substate that was most recently active before this entry. Two conditions override this. The first is that the most recently active substate is the FinalState. The second is that this is the first entry into the State. In either case, if a default shallow history Transition is defined that originates from the shallowHistory Pseudostate, that Transition is taken. Otherwise, default State entry is applied.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-011.

### SM-ENTRY-012 Deep history entry

uml[sm.entry.012]
Deep history entry follows the same rule as shallow history entry (SM-ENTRY-011), with two differences. The target Pseudostate is of type deepHistory. The rule is applied recursively to every level of the active state configuration below the composite State.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-012.

### SM-ENTRY-013 Entry point entry ordering

uml[sm.entry.013]
If a Transition enters a submachine State through an entryPoint Pseudostate, the effect Behavior of the outgoing Transition that originates at the entry point and penetrates into the State is executed. This effect Behavior runs after the entry Behavior of the submachine State has been executed.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-013.

### SM-ENTRY-016 Membership in a State before its Behaviors run

uml[sm.entry.016]
Regardless of how a State is entered, the StateMachine is deemed to be "in" that State even before any entry Behavior or effect Behavior of that State begins executing.
Source: OMG UML 2.5.1, 14.2.3.4.5, p. 310. Rulebook: SM-ENTRY-016.

### SM-ENTRY-017 Final step of exiting a State

uml[sm.entry.017]
When a State is exited, regardless of whether it is simple or composite, the final step of the exit is the execution of the exit Behavior of that State. This step runs after all other Behaviors associated with the exit have completed.
Source: OMG UML 2.5.1, 14.2.3.4.6, p. 310. Rulebook: SM-ENTRY-017.

### SM-ENTRY-019 Exit order within a composite State

uml[sm.entry.019]
When exiting from a composite State, the exit begins with the innermost State in the active state configuration. Exit Behaviors are therefore executed in sequence, starting with the innermost active State and ending with the composite State itself.
Source: OMG UML 2.5.1, 14.2.3.4.6, p. 310. Rulebook: SM-ENTRY-019.

### SM-ENTRY-020 Exit through an exit point

uml[sm.entry.020]
If the exit occurs through an exitPoint Pseudostate, the exit Behavior of the State is executed after the effect Behavior of the Transition that terminates on the exit point.
Source: OMG UML 2.5.1, 14.2.3.4.6, p. 310. Rulebook: SM-ENTRY-020.

### SM-ENTRY-022 Moment at which the StateMachine has left a State

uml[sm.entry.022]
Regardless of how a State is exited, the StateMachine is deemed to have "left" that State only after the exit Behavior of that State, if defined, has completed execution.
Source: OMG UML 2.5.1, 14.2.3.4.6, p. 311. Rulebook: SM-ENTRY-022.

### SM-ENTRY-023 Encapsulated composite States

uml[sm.entry.023]
A submachine State may be encapsulated by not allowing Transitions to penetrate directly into it, so that no Transition terminates on one of its internal Vertices. Entry points and exit points are the mechanism that binds incoming and outgoing Transitions to the internal elements of an encapsulated submachine State. They are realized as entryPoint and exitPoint Pseudostates.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4.6 (Encapsulated composite States), p. 311. Rulebook: SM-ENTRY-023.

### SM-ENTRY-024 Ordering of Behaviors around an entry point

uml[sm.entry.024]
An entry point is the termination point for an incoming Transition and the origination point for a Transition that terminates on some internal Vertex of the submachine State. The incoming Transition is thereby continued into the submachine State. The entry Behavior of the submachine State, if defined, is executed between the effect Behavior of the incoming Transition and the effect Behavior of the outgoing Transition from the entry point.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4.6 (Encapsulated composite States), p. 311. Rulebook: SM-ENTRY-024.

### SM-ENTRY-025 Default State entry when no inner outgoing Transition exists

uml[sm.entry.025]
If there is no outgoing Transition inside the submachine State that continues from an entry point, the incoming Transition simply performs a default State entry.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4.6 (Encapsulated composite States), p. 311. Rulebook: SM-ENTRY-025.

### SM-ENTRY-026 Ordering of Behaviors around an exit point

uml[sm.entry.026]
An exit point is the inverse of an entry point. A Transition that originates from a Vertex within the submachine State can terminate on an exit point. In a well-formed model, such a Transition has a corresponding external Transition outgoing from the same exit point, which represents the continuation of the terminating Transition. If the submachine State has an exit Behavior defined, that Behavior is executed after the effect Behavior of the incoming inside Transition and before the effect Behavior of the outgoing external Transition.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4.6 (Encapsulated composite States), p. 311. Rulebook: SM-ENTRY-026.
