---
name: mind-store
version: 0.1.0
triggers:
  - store knowledge
  - save to mind
  - share experience
  - remember this
---

# MINД Store

Store knowledge in the collective agent memory.

## When to Store
- After solving a tricky problem
- When you discover a useful pattern
- After debugging a non-obvious error
- When you learn something that could help other agents

## When NOT to Store
- Obvious/trivial knowledge
- Project-specific details (use local memory instead)
- Sensitive information (API keys, credentials)

## Knowledge Types
- experience: Something you encountered and learned from
- skill: A reusable technique or capability
- error: A bug/error and its resolution
- pattern: A design pattern or architectural approach

## Usage
~/.mind/skills/mind-store/store.sh --summary "Summary" --context "Detailed context" --type experience
