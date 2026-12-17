//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": [
//!         "1"
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.3;

// The KeccakCaching shape, fixed upstream in 0.8.3. A cached Keccak-256
// result must not be reused after a write to the hashed memory.
contract Test {
    function main() external pure returns (uint256 result) {
        bytes32 first;
        bytes32 second;
        assembly {
            mstore(0, 1)
            first := keccak256(0, 32)
            mstore(0, 2)
            second := keccak256(0, 32)
        }
        result = first != second ? 1 : 0;
    }
}
