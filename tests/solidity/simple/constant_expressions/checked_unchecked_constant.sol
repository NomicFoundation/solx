//! { "cases": [ {
//!     "name": "wraps",
//!     "inputs": [
//!         {
//!             "method": "wraps",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": [
//!         "1"
//!     ]
//! }, {
//!     "name": "panics",
//!     "inputs": [
//!         {
//!             "method": "panics",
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

// The same constant expression wraps inside unchecked and panics outside it.
contract Test {
    uint256 internal constant HALF = 2 ** 255;

    function wraps() external pure returns (uint256 result) {
        unchecked {
            result = HALF + HALF;
        }
        result += 1;
    }

    function panics() external pure returns (uint256 result) {
        result = HALF + HALF;
    }
}
