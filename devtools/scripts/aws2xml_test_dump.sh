#!/usr/bin/env bash
# Runs aws2xml against the current AWS account with debug logging,
# then renders the dump with sad2md.
# The output files land in the aws2xml directory.
#
#   devtools/scripts/aws2xml_test_dump.sh    runs from any directory
set -euo pipefail

export AWS2XML_LOG_LEVEL=debug

export OTLP_TRACE_BACKEND_URL=http://127.0.0.1:4319
export OTLP_METRICS_BACKEND_URL=http://127.0.0.1:4319
export OTLP_LOGGING_BACKEND_URL=http://127.0.0.1:4319

# This file lives in devtools/scripts, two levels below the repository root.
cd "$(dirname -- "${BASH_SOURCE[0]}")/../../aws2xml"

# cargo run -- --namespace my-namespace
cargo run | tee aws2xml.log
sad2md temporary_sad_aws_account_dump.xml
