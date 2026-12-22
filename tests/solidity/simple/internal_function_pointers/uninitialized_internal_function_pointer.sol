//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": {
//!         "return_data": [
//!             "0x4e487b7100000000000000000000000000000000000000000000000000000000",
//!             "0x0000005100000000000000000000000000000000000000000000000000000000"
//!         ],
//!         "exception": true
//!     }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.37;

// Calling an uninitialized internal function pointer must panic with code
// 0x51. That must hold even when a non-zero neighbour shares its packed
// slot. Legacy solc had a masking bug here, fixed upstream in 0.8.37.
contract Test {
    uint64 internal padding = type(uint64).max;
    function() internal pure returns (uint256) internal uninitialized;

    function main() external returns (uint256) {
        return uninitialized();
    }
}
