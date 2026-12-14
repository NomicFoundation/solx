//! { "modes": [ "E" ], "cases": [ {
//!     "name": "declaration",
//!     "inputs": [ { "method": "declaration", "calldata": [] } ],
//!     "expected": [ "1", "1" ]
//! }, {
//!     "name": "return",
//!     "inputs": [ { "method": "returnStatement", "calldata": [] } ],
//!     "expected": [ "64", "1", "1", "77" ]
//! }, {
//!     "name": "return_literal",
//!     "inputs": [ { "method": "f", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "declaration_literal",
//!     "inputs": [ { "method": "h", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "declaration_call",
//!     "inputs": [ { "method": "k", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "declaration_decode",
//!     "inputs": [ { "method": "m", "calldata": [ "0x20", "1", "0xffffff" ] } ],
//!     "expected": { "return_data": [ "0x08c379a000000000000000000000000000000000000000000000000000000000", "0x0000002000000000000000000000000000000000000000000000000000000000", "0x0000000146000000000000000000000000000000000000000000000000000000", "0x0000000000000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    uint256[] array;
    uint256[] other;

    function stored() internal view returns (uint256[] storage) {
        return array;
    }

    function grow() internal returns (uint256[] storage) {
        array.push(77);
        return array;
    }

    function declaration() public returns (uint256, bool) {
        (uint256[] memory first, uint256[] memory second) = (array, grow());
        bool secondFirst;
        assembly {
            secondFirst := lt(second, first)
        }
        return (first.length, secondFirst);
    }

    function returnStatement() public returns (uint256[] memory, uint256) {
        return (stored(), grow().length);
    }

    function g() internal view returns (uint256[] memory, string memory) {
        return (array, "abc");
    }

    function f() public returns (bool r) {
        array.push(1);
        (uint256[] memory a, string memory s) = g();
        assembly { r := lt(a, s) }
    }

    function h() public returns (bool r) {
        array.push(1);
        (string memory s, uint256[] memory a) = ("abc", array);
        assembly { r := lt(a, s) }
    }

    function p() internal view returns (uint256[] storage, uint256[] storage) {
        return (array, other);
    }

    function q() internal pure returns (uint256) {
        revert("F");
    }

    function k() public returns (bool r) {
        array.push(1);
        other.push(2);
        (uint256[] memory a, uint256[] memory b) = p();
        assembly { r := lt(b, a) }
    }

    function m(uint256[][] calldata x) external pure returns (uint256) {
        (uint256[][] memory a, uint256 b) = (x, q());
        return a.length + b;
    }
}
