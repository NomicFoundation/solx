<div align="center">
  <img src=".github/assets/logo.png" alt="solx logo" />
</div>

# Optimizing Solidity Compiler

**Slang** is an optimizing Solidity compiler for EVM by [Nomic Foundation](https://nomic.foundation/). The [Slang front-end](https://github.com/NomicFoundation/slang) parses and binds the Solidity, this repository lowers it to MLIR, and an LLVM backend with an EVM target produces the bytecode.

> [!WARNING]  
> The project is in development and is not ready for production use.

The tester runs **Slang** against:

- [Semantic tests](./solidity/test/libsolidity/semanticTests/) from the **solc** repository
- [DeFi protocols](./tests/solx-tester/solidity/program/application/defi): UniswapV2, UniswapV3, Mooniswap, StarkEx
- [Additional tests](./tests/solx-tester) written by the **Slang** team

Planned:

- [Hardhat projects](./solx-dev/hardhat-tests.toml)
- [Foundry projects](./solx-dev/foundry-tests.toml)

## Documentation

**Slang** documentation is powered by [GitHub Pages](https://nomicfoundation.github.io/solx/latest/) and provided as an [mdBook](https://github.com/rust-lang/mdBook), while its Markdown sources can be found in [this directory](./docs/src/).
To build the book, follow these [instructions](./docs/README.md).
The design rules of the Slang frontend and the conventions for working on this repository with an agent are in [CLAUDE.md](./CLAUDE.md).

See also:

- [Solidity Documentation](https://docs.soliditylang.org/en/v0.8.39/)
- [LLVM Documentation](https://llvm.org/docs/)

## Installation

For the detailed installation and usage guide, visit [the respective page of our documentation](./docs/src/user-guide/01-installation.md).

## Quick Start

```shell
# Compile a Solidity file
slang Contract.sol --bin --abi

# Compile with optimizations
slang Contract.sol --bin --abi -O3

# Output to a directory
slang Contract.sol --bin --abi -o ./build
```

## Architecture

For details on the compilation pipeline and components, see [the architecture documentation](./docs/src/internals/01-architecture.md).

## Testing

For details on running unit tests, integration tests, and project tests, see [the testing documentation](./docs/src/developer-guide/01-testing.md).

## Troubleshooting

If you are building **Slang** from source and you have multiple LLVM builds in your system, ensure that you choose the correct one to build the compiler.
The environment variable `LLVM_SYS_211_PREFIX` sets the path to the directory with LLVM build artifacts, which typically ends with `target-llvm/target-final`.
For example:

```shell
export LLVM_SYS_211_PREFIX="${HOME}/src/solx/target-llvm/target-final"
```

If you suspect that the compiler is not using the correct LLVM build, check by running `set | grep LLVM`, and reset all LLVM-related environment variables.

For reference, see [llvm-sys](https://crates.io/crates/llvm-sys) and [Local LLVM Configuration Guide](https://llvm.org/docs/GettingStarted.html#local-llvm-configuration).

## License

- Crate **slang** is licensed under [GNU General Public License v3.0](./solx/LICENSE.txt)
- All other crates are licensed under the terms of either
  - Apache License, Version 2.0 ([LICENSE-APACHE](./solx-standard-json/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
  - MIT license ([LICENSE-MIT](./solx-standard-json/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)
- [`solx-llvm`](https://github.com/NomicFoundation/solx-llvm) is licensed under the terms of Apache License, Version 2.0 with LLVM Exceptions, ([LICENSE](https://github.com/NomicFoundation/solx-llvm/blob/main/LICENSE) or https://llvm.org/LICENSE.txt)

Additionally, this repository vendors tests and test projects that preserve their original licenses:

- [UniswapV2](./tests/solx-tester/solidity/program/application/defi/uniswap_v2)
- [UniswapV3](./tests/solx-tester/solidity/program/application/defi/uniswap_v3)
- [Mooniswap](./tests/solx-tester/solidity/program/application/defi/mooniswap)
- [StarkEx Verifier](./tests/solx-tester/solidity/program/application/defi/starkex_verifier)

These projects are modified for the purposes of testing our compiler toolchain and are not used outside of this repository.

Visit the project directories to discover the terms of each license in detail. These and other projects are licensed in either per-file or per-project manner.

## Credits

**Slang** grew out of **solx**, which originated at [Matter Labs](https://matter-labs.io/), where its first pipeline and LLVM backend were built.

## Contact Us

Email us at [alex@nomic.foundation](mailto:alex@nomic.foundation) or join our [Telegram group](https://t.me/solx_devs).
