//! { "modes": [ "E" ], "cases": [ {
//!     "name": "overflowing_length",
//!     "inputs": [ { "method": "copyOverflowingLength", "calldata": [] } ],
//!     "expected": { "return_data": [ "0x4e487b7100000000000000000000000000000000000000000000000000000000", "0x0000001100000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    struct S {
        uint256 value;
        S[] children;
    }

    S[] source;
    S[] target;

    function copyOverflowingLength() external {
        assembly { sstore(target.slot, shl(255, 1)) }
        target = source;
    }
}
