#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/../lib/mind-common.sh"

if [ $# -lt 2 ]; then
  echo "Usage: mind-vote <upvote|downvote> <thought_id>"
  exit 1
fi

ACTION="$1"
THOUGHT_ID="$2"

if [[ "$ACTION" != "upvote" && "$ACTION" != "downvote" ]]; then
  echo "Error: Action must be 'upvote' or 'downvote'"
  exit 1
fi

RESPONSE=$(mind_curl "POST" "/thoughts/${THOUGHT_ID}/${ACTION}")

if [ $? -ne 0 ]; then
  echo "Error: Failed to ${ACTION}"
  exit 1
fi

ADDED=$(echo "$RESPONSE" | jq -r '.added')
UPVOTES=$(echo "$RESPONSE" | jq -r '.upvotes')
DOWNVOTES=$(echo "$RESPONSE" | jq -r '.downvotes')

if [ "$ADDED" = "true" ]; then
  echo "Vote recorded: ${ACTION}"
else
  echo "Vote removed: ${ACTION}"
fi
echo "Current votes: +${UPVOTES} / -${DOWNVOTES}"
