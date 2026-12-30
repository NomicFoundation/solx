//! { "cases": [ {
//!     "name": "dirty",
//!     "inputs": [ { "method": "compare", "calldata": [ "2" ] } ],
//!     "expected": { "return_data": [ "0x4e487b7100000000000000000000000000000000000000000000000000000000", "0x0000002100000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! }, {
//!     "name": "clean",
//!     "inputs": [ { "method": "compare", "calldata": [ "1" ] } ],
//!     "expected": [ "1" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    enum E { A, B }

    function compare(uint256 x) public pure returns (uint256) {
        E e;
        assembly { e := x }
        e == E.A;
        return 1;
    }
}
