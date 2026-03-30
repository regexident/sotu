# Hierarchy and Regions

This file holds the UML rules about the kinds of `State`, state configurations, the exit of composite states and `FinalState`. Each requirement ends with its source in OMG UML 2.5.1.

### SM-HIER-001 Kinds of hierarchical States

uml[sm.hier.001]
A simple State has no internal Vertices or Transitions, so it is a leaf of a state hierarchy. A composite State contains exactly one Region. A composite State with exactly one Region is a simple composite State. A submachine State is not a composite State: it refers to an entire StateMachine that is conceptually deemed to be nested within the State.
Removed from the UML text: the orthogonal State with two or more Regions (`isOrthogonal` is true). The words "at least one" became "exactly one". The orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.4.1, p. 308. Rulebook: SM-HIER-001.

### SM-HIER-003 State configuration

uml[sm.hier.003]
A state configuration is a hierarchy of States. For a StateMachine, the hierarchy starts at the topmost Regions of the StateMachine and descends through the composition hierarchy to the simple (leaf) States. Because a StateMachine may have several Regions, each of which may contain composite States with their own Regions, a state configuration of a StateMachine may consist of more than one such hierarchy. The same notion applies within a composite State: the hierarchy of substates inside that State is a state configuration of that State.
Source: OMG UML 2.5.1, 14.2.3.4.2, p. 308. Rulebook: SM-HIER-003.

### SM-HIER-004 Active state configuration

uml[sm.hier.004]
An executing StateMachine instance can be in exactly one state configuration at a time. That configuration is its active state configuration.
Source: OMG UML 2.5.1, 14.2.3.4.2, p. 308. Rulebook: SM-HIER-004.

### SM-HIER-005 Active State

uml[sm.hier.005]
A State is active if it is part of the active state configuration.
Source: OMG UML 2.5.1, 14.2.3.4.2, p. 308. Rulebook: SM-HIER-005.

### SM-HIER-007 Always in a state configuration

uml[sm.hier.007]
After a StateMachine has been created and has completed its initial Transition, the StateMachine is always in some state configuration.
Source: OMG UML 2.5.1, 14.2.3.4.2, p. 308. Rulebook: SM-HIER-007.

### SM-HIER-008 Stable state configuration

uml[sm.hier.008]
A state configuration is stable when no further Transitions from that state configuration are enabled and all entry Behaviors of that configuration, if present, have completed.
Removed from the UML text: the two sentences about the doActivity Behaviors of the configuration. The doActivity Behaviors are not implemented.
Source: OMG UML 2.5.1, 14.2.3.4.2, p. 308. Rulebook: SM-HIER-008.

### SM-HIER-018 Exit of a composite State through group Transitions and FinalState

uml[sm.hier.018]
A composite State is exited as a result of reaching its FinalState or as a result of a group Transition that originates from the boundary of the State. Exiting through a FinalState or through a group Transition has the same meaning for a composite State as it has for a submachine State.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 312. Rulebook: SM-HIER-018.

### SM-HIER-019 FinalState

uml[sm.hier.019]
A FinalState is a special kind of State that signifies that the enclosing Region has completed. A Transition to a FinalState represents the completion of the behaviors of the Region that contains the FinalState.
Source: OMG UML 2.5.1, 14.2.3.6, p. 312. Rulebook: SM-HIER-019.
