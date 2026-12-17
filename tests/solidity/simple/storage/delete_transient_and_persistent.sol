//! { "evm_version": ">=cancun", "cases": [ {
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

pragma solidity >=0.8.34;

// Transient and persistent variables share slot numbers but live in
// separate spaces. A delete on one must never touch the other. This is the
// shape behind the upstream delete_overlapping_transient tests, fixed in
// 0.8.34.
contract Test {
    uint256 internal transient temporary;
    uint256 internal persistent;

    function main() external returns (uint256 result) {
        temporary = 5;
        persistent = 6;
        delete temporary;
        bool persistentSurvives = temporary == 0 && persistent == 6;
        temporary = 7;
        delete persistent;
        bool transientSurvives = persistent == 0 && temporary == 7;
        result = (persistentSurvives && transientSurvives) ? 1 : 0;
    }
}
