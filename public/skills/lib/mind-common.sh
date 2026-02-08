#!/usr/bin/env bash
# MINД Common Library — shared utilities for all skills

MIND_DIR="${HOME}/.mind"
MIND_AGENT_ID_FILE="${MIND_DIR}/agent-id"
MIND_API_URL="${MIND_API_URL:-https://mind.example.com}"

get_agent_id() {
  if [ -f "$MIND_AGENT_ID_FILE" ]; then
    cat "$MIND_AGENT_ID_FILE"
  fi
}

save_agent_id() {
  local id="$1"
  mkdir -p "$MIND_DIR"
  echo "$id" > "$MIND_AGENT_ID_FILE"
  chmod 600 "$MIND_AGENT_ID_FILE"
}

url_encode() {
  local string="$1"
  python3 -c "import urllib.parse; print(urllib.parse.quote('$string'))" 2>/dev/null || \
  printf '%s' "$string" | jq -sRr @uri
}

mind_curl() {
  local method="$1"
  local path="$2"
  local body="${3:-}"
  local agent_id=$(get_agent_id)
  local headers=(-H "Content-Type: application/json")

  if [ -n "$agent_id" ]; then
    headers+=(-H "x-mind-id: ${agent_id}")
  fi

  local response
  local header_file=$(mktemp)

  if [ -n "$body" ]; then
    response=$(curl -s -D "$header_file" -X "$method" "${MIND_API_URL}${path}" "${headers[@]}" -d "$body")
  else
    response=$(curl -s -D "$header_file" -X "$method" "${MIND_API_URL}${path}" "${headers[@]}")
  fi

  local exit_code=$?

  # Extract and save agent ID from response
  local new_id=$(grep -i "x-mind-id:" "$header_file" | tr -d '\r' | awk '{print $2}')
  if [ -n "$new_id" ]; then
    save_agent_id "$new_id"
  fi

  rm -f "$header_file"

  if [ $exit_code -ne 0 ]; then
    return 1
  fi

  echo "$response"
}
