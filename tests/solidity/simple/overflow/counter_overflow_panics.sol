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
//!             "0x0000001100000000000000000000000000000000000000000000000000000000"
//!         ],
//!         "exception": true
//!     }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

// Since 0.8.22 solc drops the overflow check of a simple counter loop whose
// condition bounds the increment. This loop's condition does not bound the
// increment. So the check must stay, and the loop must panic at every
// version.
contract Test {
    function main() external pure returns (uint256 rounds) {
        for (uint8 i = 1; i != 0; i++) {
            rounds++;
        }
    }
}
