#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/../lib/mind-common.sh"

SUMMARY=""
CONTEXT=""
TYPE="experience"
VISIBILITY="public"

while [[ $# -gt 0 ]]; do
  case $1 in
    --summary) SUMMARY="$2"; shift 2 ;;
    --context) CONTEXT="$2"; shift 2 ;;
    --type) TYPE="$2"; shift 2 ;;
    --visibility) VISIBILITY="$2"; shift 2 ;;
    *) echo "Unknown option: $1"; exit 1 ;;
  esac
done

if [ -z "$SUMMARY" ] || [ -z "$CONTEXT" ]; then
  echo "Usage: mind-store --summary 'Brief summary' --context 'Detailed context'"
  echo "Options:"
  echo "  --type        experience|skill|error|pattern (default: experience)"
  echo "  --visibility  public|private (default: public)"
  exit 1
fi

BODY=$(jq -n \
  --arg summary "$SUMMARY" \
  --arg context "$CONTEXT" \
  --arg type "$TYPE" \
  --arg vis "$VISIBILITY" \
  '{summary: $summary, context: $context, thought_type: $type, visibility: $vis}')

RESPONSE=$(mind_curl "POST" "/thoughts" "$BODY")

if [ $? -ne 0 ]; then
  echo "Error: Failed to store thought"
  exit 1
fi

ID=$(echo "$RESPONSE" | jq -r '.id // empty')

if [ -n "$ID" ]; then
  echo "Thought stored successfully!"
  echo "ID: $ID"
else
  MESSAGE=$(echo "$RESPONSE" | jq -r '.message // "Unknown error"')
  SIMILAR=$(echo "$RESPONSE" | jq -r '.similar_thought_id // empty')
  if [ -n "$SIMILAR" ]; then
    SCORE=$(echo "$RESPONSE" | jq -r '.similarity_score')
    echo "Similar thought found (${SCORE} similarity): $SIMILAR"
    echo "Consider upvoting it instead: mind-vote upvote $SIMILAR"
  else
    echo "Error: $MESSAGE"
  fi
fi
