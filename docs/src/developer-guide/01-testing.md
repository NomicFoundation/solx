# Testing

This page describes how to run tests for the **Slang** compiler and the format of test files.

## Unit and CLI Tests

Run the standard Rust test suite:

```shell
# Run all tests (unit + CLI)
cargo test

# Run only unit tests
cargo test --lib

# Run only CLI/integration tests (the test target is named `mod`)
cargo test --test mod

# Run a specific test
cargo test --test mod -- cli::bin::default
```

## CLI Guide Examples

Every ```` ```console ```` block in the
[CLI user guide](../user-guide/02-command-line-interface.md) is an executable
[trycmd](https://docs.rs/trycmd) case, run by the `docs_examples` CLI test
(`solx/tests/cli/docs_examples.rs`) with the rest of the suite. The commands
run in a temporary sandbox seeded from `02-command-line-interface.in/`, and
the output lines in the guide must match the compiler's actual output.

When the test fails after an intentional output change, regenerate the stale
blocks in place and review the documentation diff:

```shell
TRYCMD=overwrite cargo test -p slang --test mod docs_examples
```

Overwriting preserves `...` line elisions, but inline `[..]` wildcards on
lines that no longer match are expanded to the literal output and must be
restored by hand — watch for benchmark timings and for hex-encoded DWARF
output.

For version bumps, do not use `TRYCMD=overwrite`: the CBOR trailer lines that
carry the version also carry a `[..]` metadata-digest wildcard, and a blessed
literal digest only breaks on the next Slang re-pin. Update the version in the
trailer lines directly instead: the three bytes after `65736c616e6743` (the
`slang` key and its byte-string header) are the major, minor and patch numbers.

## Integration Tests

The **solx-tester** tool runs integration tests by compiling contracts and executing them with [revm](https://github.com/bluealloy/revm).

```shell
# Build the compiler and tester
cargo build --release

# Run all integration tests
./target/release/solx-tester --solidity-compiler ./target/release/slang

# Run tests for a specific file
./target/release/solx-tester --solidity-compiler ./target/release/slang --path tests/solx-tester/solidity/default.sol

# Run tests with specific optimizer settings
./target/release/solx-tester --solidity-compiler ./target/release/slang --optimizer M3B3
```

### Filtering Options

- `--optimizer <PATTERN>` — Filter by optimizer settings. Examples:
  - `M3B3` — Match exact optimizer level
  - `M^B3` — Match M3 or Mz with B3
  - `M*B*` — Match any M and B levels
- `--path <PATTERN>` — Run only tests whose path contains the pattern.

## Foundry and Hardhat Projects

The **solx-dev** tool can run tests against real-world Foundry and Hardhat projects:

```shell
# Build solx-dev
cargo build --release --bin solx-dev

# Run Foundry project tests
./target/release/solx-dev test foundry --test-config-path solx-dev/foundry-tests.toml

# Run Hardhat project tests
./target/release/solx-dev test hardhat --test-config-path solx-dev/hardhat-tests.toml
```

The test configurations list projects that are cloned and tested automatically. See [foundry-tests.toml](https://github.com/NomicFoundation/solx/blob/main/solx-dev/foundry-tests.toml) and [hardhat-tests.toml](https://github.com/NomicFoundation/solx/blob/main/solx-dev/hardhat-tests.toml) for the full list of tested projects.

Projects are set up once in `temp-foundry-projects-cache/` and `temp-hardhat-projects-cache/` (`--projects-cache-dir`) and reused until their configuration entry, the Node.js version or `solx-dev` changes. Projects removed from the configuration are removed from the cache.

## Sourcify Corpus

The Sourcify sweep compiles each contract of a pinned Sourcify corpus with `slang --standard-json`.

When `slang` fails without timing out, the latest solx release compiles the same contract. This tells a `slang` gap apart from input neither compiler accepts.

```shell
cargo build --release --bin slang --bin solx-dev

# The committed fixtures
./target/release/solx-dev test sourcify --local-corpus-dir tests/sourcify-sweep/fixtures
./target/release/solx-dev test sourcify-report --results-path temp-sourcify-reports/results.jsonl

# The first 100 contracts of the pinned corpus
./target/release/solx-dev test sourcify --limit 100

# One shard of the pinned corpus, as a CI job runs it
./target/release/solx-dev test sourcify --shard-count 24 --shard-index 0 --memory-limit-mib 6144
```

[sourcify-tests.toml](https://github.com/NomicFoundation/solx/blob/main/solx-dev/sourcify-tests.toml) pins the corpus release and names the two compilers.

Each contract becomes one standard JSON input:

- its sources inline under their original paths
- `evmVersion`, `libraries`, `remappings` and `viaIR` passed through verbatim
- bytecode as the only output
- every version pragma rewritten to `pragma solidity >=<--solidity-version>;`, so both compilers accept the same input

| Outcome | Meaning |
|---|---|
| `ok` | No error diagnostics and bytecode for a contract of the target source |
| `candidate-fail` | `slang` fails and the latest solx release compiles |
| `both-fail` | Both fail |
| `timeout` | `slang` exceeded `--timeout` |

The report ranks failures by normalized diagnostic, with example contracts. CI runs the sweep on every push to `main` and on pull requests labelled `ci:sourcify-sweep`, where the report becomes a pull request comment.

## Test Collection

**solx-tester** runs the tests under `tests/solx-tester/` and the upstream [Solidity semantic tests](https://github.com/argotorg/solidity/tree/v0.8.39/test/libsolidity/semanticTests).

### Layout

A test sits at `tests/solx-tester/<language>/<kind>/<concept>/…/<test>`.

| Level | Criterion | Values |
|---|---|---|
| language | the language of the source | `solidity`, `yul`, `llvm_ir` |
| kind | what the test pins | `language`: a concept of the language; `compiler`: a mechanism of solx that the language leaves open; `program`: an algorithm, a data structure or an application, a contract that one case of dependent inputs pins as a whole, or a contract generated by a compiler, kept whole |
| concept | from genus to species | under `language/`: for Solidity, the chapters and sections of the documentation's *Language Description* and *Internals*; for Yul, the expressions, literals, statements and builtins of the Yul documentation, and the precompiles; for LLVM IR, the constructs of the LLVM Language Reference with the EVM address spaces, intrinsics and calling convention. Under `compiler/`: one directory per mechanism or setting of solx: `optimization/` for the optimizer at any stage, `scheduling/` and `stack/` for back-end code generation, `control_flow/` for the handling of control flow graphs, `address_space/` for the address spaces of the EVM target, `runtime_library/` for the functions the EVM target defines, `recursive_struct_detection/` for the front end, `revert_strings/` for a setting. Under `program/`: what the program is: `algorithm/`, `data_structure/`, `application/`, `exploit/`, `emulated_evm_operation/` (an EVM operation written in generic LLVM IR) |

A test goes to the most specific concept that covers what it pins. A smoke test pins the toolchain as a whole and sits at the root of its language, with the test without cases. A test nested in a multi-file test keeps its inner path. A test pins the concept its name and functions show; a concept it only uses to set up or read its result is not pinned: the public getter that returns the value, the ABI coding of the call, a compound assignment that stores the result, a dirty value in a test of another operation. Where a test pins two concepts whose homes differ, the first row naming one of them decides:

| Test | Home |
|---|---|
| a mechanism of solx, as the test's name says (spill, stack, scheduling, folding, the detection of recursive types), or a failure of a pass, of a back-end stage, of the optimizer at certain levels, or of a compiler setting, as its comment or the title of the report it links says | `compiler/` |
| the order of state variable initializers, constructors and the arguments of base constructors | `language/contract/constructor/initialization_order/` |
| the order in which Solidity evaluates operands, arguments, call options and the sides of an assignment, as its subject | `language/expression/evaluation_order/` |
| the order in which Yul evaluates arguments | `language/inline_assembly/evaluation_order/` |
| a parenthesized expression, as its subject | `language/expression/parenthesized_expression/` |
| a conversion between types, as its subject | `language/type/conversion/` |
| a literal of a value type (number, string, hexadecimal, address, bool), as its subject, in any context | `language/type/literal/` |
| a dirty input of an operation of Solidity | `language/internals/cleanup/` |
| padding and tails of encoded data | `language/internals/abi/` |
| a recursive struct, also its copy and `delete` | `language/type/struct/recursive/` |
| `bytes` or `string` themselves, read, written, copied or stored: index access, `push` and `pop`, `delete` of an element, copy between data locations, state variables and their getters | `language/type/array/bytes_and_string/` |
| ternary, compound assignment, increment and decrement, `delete`, precedence, as its subject | `language/type/operator/` |
| an operator of one type, also its overflow and `unchecked` forms | that type, in the directory of the operator: `language/type/integer/arithmetic/addition/` |
| `assert`, `require`, `revert` with a reason string or without data, `try`/`catch`; a Panic of an operation stays with the operation | `language/expression/error_handling/` |
| declaring and reverting with custom errors | `language/contract/error/` |
| ABI encoding and decoding, explicit (`abi.*`) or implicit (call data, return data), as its subject | `language/internals/abi/` |
| getters, as their subject | `language/contract/state_variable/getter/` |
| `new`, with or without salt | `language/expression/contract_creation/` |
| `new T[](n)` and the default values of memory arrays | `language/type/array/allocation/` |
| copying between data locations | the copied type: `language/type/array/copy/`, `language/type/struct/copy/` |
| the allocator: free memory pointer, rounding | `language/internals/memory_layout/` |
| storage packing | `language/internals/storage_layout/` |
| a variant of a program written to exercise one concept, as its folder or name says: sorting with function pointers, a recursive factorial | that concept |
| an algorithm, a data structure or an application, as its name says; a contract that one case of dependent inputs pins as a whole; a contract generated by a compiler, kept whole | `program/` |

A regression of the lowering of a construct, a report that names only a construct, a failure without optimization, or a remark on solc's own pipeline keeps a test with its construct. A test is placed from its content.

A name says what the test pins, in the language's own terms (`int8`, `block_basefee`, `less_than`), in singular snake_case.

### Test Format

A single-file test is one source file with its metadata in comments that start with `!`, such as `//!` for Solidity. A multi-file test is a directory with a `test.json`, which holds its metadata and names its source files.

### Metadata

Metadata is a JSON object that contains the following fields:

- `cases` — An array of test cases (described below).
- `contracts` — Used for multi-file tests to describe the contract instances to deploy. In single-file tests, only one `Test` contract instance is deployed.
```json
"contracts": {
    "Main": "main.sol:Main",
    "Callable": "callable.sol:Callable"
}
```
- `libraries` — An optional field that specifies library addresses for linker:
```json
"libraries": {
    "libraries/UQ112x112.sol": { "UQ112x112": "UQ112x112" },
    "libraries/Math.sol": { "Math": "Math" }
}
```
- `ignore` — An optional flag that disables a test.
- `modes` — An optional field that specifies mode filters. `Y` stands for Yul pipeline, `E` for EVM assembly pipeline. Compiler versions can be specified as SemVer ranges:
```json
"modes": [
    "Y",
    "E",
    "E >=0.8.30"
]
```
- `group` — An optional string field that specifies a test group for benchmarking.

### Test Cases

All test cases are executed in a clean context, making them independent of each other.

Each test case contains the following fields:

- `name` — A string name.
- `comment` — An optional string comment.
- `inputs` — An array of inputs (described below).
- `expected` — The expected return data for the last input.
- `ignore`, `modes` — Same as in test metadata.

### Inputs

Inputs specify the contract calls in the test case:

- `comment` — An optional string comment.
- `instance` — The contract instance to call. Default: `Test`.
- `caller` — The caller address. Default: `0xdeadbeef01000000000000000000000000000000`.
- `method` — The method to call:
    1. `#deployer` for the deployer call.
    2. `#fallback` to perform a call with raw calldata.
    3. Any other string is recognized as a function name. The function selector will be prepended to the calldata.
- `calldata` — The input calldata:
    1. A hexadecimal string: `"calldata": "0x00"`
    2. A numbers array (hex, decimal, or instance addresses). Each number is padded to 32 bytes: `"calldata": ["1", "2"]`
- `value` — An optional `msg.value`, a decimal number with ` wei` or ` ETH` suffix.
- `storage` — Storage values to set before the call:
```json
"storage": {
    "Test.address": ["1", "2", "3", "4"]
}
```
- `expected` — The expected return data:
    1. An array of numbers: `"expected": ["1", "2"]`
    2. Extended format with `return_data`, `exception`, and `events`:
```json
"expected": {
    "return_data": ["0x01"],
    "events": [
        {
            "topics": [
                "0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef"
            ],
            "values": ["0xff"]
        }
    ],
    "exception": false
}
```

The `expected` field can be an array of objects if different expected data is needed for different compiler versions. Use `compiler_version` as a SemVer range in extended expected format.

Notes:
- `InstanceName.address` can be used in expected, calldata, and storage fields to insert a contract instance address.
- If a deployer call is not specified for an instance, it will be generated automatically with empty calldata.

### Upstream Solidity Semantic Tests

These tests follow the [Solidity semantic test format](https://github.com/argotorg/solidity/tree/v0.8.39/test/libsolidity/semanticTests).
Test descriptions and expected results are embedded as comments in the test file. Lines begin with `//` for Solidity files. The beginning of the test description is indicated by a comment line containing `----`.
