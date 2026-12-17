<!-- armadai:begin -->
You lead.

## Delegation

Delegate with the Agent tool, naming the subagent by its id.

### Agents

- `dev`: Builds

### Flow `ship`

Steps:

- `build` (agent `dev`)
- `plan` (agent `lead`)

Transitions:

- `plan` -> `build`

### Marking delegations

Start the `description` of every Agent call to an agent that holds a step with `[<flow>/<step>#<lot>]`, for example `[lot/plan#12] write the plan`. `#<lot>` is optional: it names one batch of work (up to 40 letters, digits, `.` or `-`; `Y2` and `y2` are two lots), so that two batches of one flow stay apart in `armadai flow status`. A free agent needs no marker. Ask the agent to end its reply with `REF: <ref>` after its `STATE:` line when it produced something to point at (a branch, a merge request): up to 64 letters, digits or `._/#-`. Under policy.delegation: strict the gate refuses a delegation without it.
<!-- armadai:end -->
