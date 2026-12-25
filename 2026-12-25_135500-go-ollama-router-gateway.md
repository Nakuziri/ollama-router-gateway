# Plan: Go-based Ollama Router Gateway

## Goal
Create a resource-optimal, type-safe Go gateway to load-balance Ollama requests across multiple GPUs and machines with non-invasive concurrency limits.

## Current context / assumptions
- **nakuServer**: Contains 2 Ollama containers (3050, 5060ti).
- **nakuPc**: Contains a standalone Ollama instance (Tailscale IP).
- **Network**: LAN + Tailscale for cross-machine routing.
- **Constraint**: Must not overwhelm host machines; must be containerized on `nakuServer`.

## Architecture / proposed approach
A Go binary acting as a reverse proxy. It maintains an in-memory registry of nodes, each with an atomic "in-flight" counter and a hard concurrency cap. It routes requests using a "Least Connections" filter, prioritized by model availability and user-defined heuristics.

## Project Structure (Go Workspace)
- `gateway-core`: Routing logic, balancer, intent matching, limits.
- `gateway-api`: HTTP handlers, middleware, request/response mapping.
- `gateway-common`: Shared types, error definitions, logging.
- `configs/`: Configuration files (nodes.toml, production.toml).

## Step-by-step tasks

### Task 1: Project Initialization & Workspace Setup
Initialize the Go workspace and sub-packages.
- **Action**: Create the directory structure and `go.mod` files for `core`, `api`, and `common`.
- **Verification**: Run `go list ./...` to verify module structure.

### Task 2: Common Library & Error Handling
Define the shared domain types and error models.
- **File**: `gateway-common/models.go`, `gateway-common/errors.go`
- **Action**: Implement shared structs for requests/responses and custom error types.
- **Verification**: Unit tests for model serialization.

### Task 3: Node Registry & Health Check (Core)
Implement the data structures for Nodes and a background health check.
- **File**: `gateway-core/registry/node.go`
- **Action**: Implement Node struct with `sync/atomic` for in-flight counts and a background goroutine for node status polling.
- **Verification**: Unit tests for registry updates and availability checks.

### Task 4: Load Balancing Logic (Core)
Implement the Least Connections algorithm.
- **File**: `gateway-core/balancer/balancer.go`
- **Logic**: Filter nodes by model support and `IsAvailable()` check. Pick the minimum `InFlight` candidate.
- **Verification**: Unit tests with mocked node states.

### Task 5: Intent Matching & Heuristics (Core)
Map user prompts to specific models.
- **File**: `gateway-core/intent/matcher.go`
- **Action**: Create a keyword-based intent matcher.
- **Verification**: Unit tests for various prompt types.

### Task 6: Proxy Handler & Concurrency Limits (API)
Implement HTTP handlers and `sync.WaitGroup` / Semaphores for concurrency limits.
- **File**: `gateway-api/handlers/proxy.go`
- **Action**: Create the `/api/generate` and `/api/chat` handlers. Implement the per-node concurrency limits.
- **Verification**: Integration test with a local Ollama instance.

### Task 7: Configuration & Dockerization
Finalize config and containerize.
- **Action**: Create `Dockerfile` and `nodes.toml`.
- **Verification**: Build and run the container.

## Tests / validation
1. **Unit Tests**: 90% coverage on `balancer` and `intent` logic.
2. **Integration Tests**: Verify end-to-end flow via Tailscale to `nakuPc`.
3. **Load Tests**: Run `k6` or `wrk` to verify concurrency caps and latency.

## Risks, tradeoffs, and open questions
- **Tailscale Latency**: Routing to `nakuPc` will incur Tailscale overhead.
- **Hardware Monitoring**: Uses Request Count as a proxy for GPU load; doesn't read raw `nvidia-smi`.
