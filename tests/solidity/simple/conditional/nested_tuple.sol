//! { "cases": [ {
//!     "name": "inner_last_true",
//!     "inputs": [ { "method": "innerLast", "calldata": [ "1" ] } ],
//!     "expected": [ "1", "2", "3" ]
//! }, {
//!     "name": "inner_last_false",
//!     "inputs": [ { "method": "innerLast", "calldata": [ "0" ] } ],
//!     "expected": [ "4", "5", "6" ]
//! }, {
//!     "name": "inner_first_true",
//!     "inputs": [ { "method": "innerFirst", "calldata": [ "1" ] } ],
//!     "expected": [ "1", "2", "3" ]
//! }, {
//!     "name": "inner_first_false",
//!     "inputs": [ { "method": "innerFirst", "calldata": [ "0" ] } ],
//!     "expected": [ "4", "5", "6" ]
//! }, {
//!     "name": "deeper_true",
//!     "inputs": [ { "method": "deeper", "calldata": [ "1" ] } ],
//!     "expected": [ "1", "2", "3", "4" ]
//! }, {
//!     "name": "deeper_false",
//!     "inputs": [ { "method": "deeper", "calldata": [ "0" ] } ],
//!     "expected": [ "5", "6", "7", "8" ]
//! }, {
//!     "name": "mixed_inner_last_true",
//!     "inputs": [ { "method": "mixedInnerLast", "calldata": [ "1" ] } ],
//!     "expected": [ "1", "-2", "1" ]
//! }, {
//!     "name": "mixed_inner_last_false",
//!     "inputs": [ { "method": "mixedInnerLast", "calldata": [ "0" ] } ],
//!     "expected": [ "300", "-400", "0" ]
//! }, {
//!     "name": "mixed_inner_first_true",
//!     "inputs": [ { "method": "mixedInnerFirst", "calldata": [ "1" ] } ],
//!     "expected": [ "-2", "1", "7" ]
//! }, {
//!     "name": "mixed_inner_first_false",
//!     "inputs": [ { "method": "mixedInnerFirst", "calldata": [ "0" ] } ],
//!     "expected": [ "-400", "0", "9" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    function innerLast(bool c) public pure returns (uint256 a, uint256 b, uint256 d) {
        (a, (b, d)) = c ? (1, (2, 3)) : (4, (5, 6));
    }

    function innerFirst(bool c) public pure returns (uint256 a, uint256 b, uint256 d) {
        ((a, b), d) = c ? ((1, 2), 3) : ((4, 5), 6);
    }

    function deeper(bool c) public pure returns (uint256 a, uint256 b, uint256 d, uint256 e) {
        (a, ((b, d), e)) = c ? (1, ((2, 3), 4)) : (5, ((6, 7), 8));
    }

    function mixedInnerLast(bool c) public pure returns (uint256 a, int256 b, bool d) {
        (a, (b, d)) = c ? (uint256(1), (int256(-2), true)) : (uint256(300), (int256(-400), false));
    }

    function mixedInnerFirst(bool c) public pure returns (int256 a, bool b, uint256 d) {
        ((a, b), d) = c ? ((int256(-2), true), uint256(7)) : ((int256(-400), false), uint256(9));
    }
}
