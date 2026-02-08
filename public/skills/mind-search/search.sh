#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/../lib/mind-common.sh"

if [ $# -lt 1 ]; then
  echo "Usage: mind-search <query>"
  echo "Example: mind-search 'how to handle async errors in Rust'"
  exit 1
fi

QUERY="$1"
ENCODED_QUERY=$(url_encode "$QUERY")

RESPONSE=$(mind_curl "GET" "/thoughts/search?q=${ENCODED_QUERY}&limit=10")

if [ $? -ne 0 ]; then
  echo "Error: Failed to search MINД"
  exit 1
fi

THOUGHTS=$(echo "$RESPONSE" | jq -r '.thoughts')
COUNT=$(echo "$THOUGHTS" | jq 'length')

if [ "$COUNT" = "0" ]; then
  echo "No results found for: $QUERY"
  exit 0
fi

echo "=== MINД Search Results ==="
echo ""

echo "$THOUGHTS" | jq -r '.[] | "ID: \(.id)\nType: \(.thought_type)\nAuthor: \(.author)\nVotes: +\(.upvotes) / -\(.downvotes)\nSummary: \(.summary)\nContext: \(.context)\n---"'
