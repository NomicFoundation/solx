//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main(uint256)",
//!             "calldata": [
//!                 "24"
//!             ]
//!         }
//!     ],
//!     "expected": [
//!         "1300"
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

// Mutual recursion with enough locals to need the spill area. The frames of
// both functions must survive the recursion.
contract Test {
    function even(uint256 depth) internal pure returns (uint256) {
        uint256 a = depth + 1;
        uint256 b = a * 3;
        uint256 c = b ^ depth;
        uint256 d = c + a;
        uint256 e = d * 2;
        uint256 f = e - b;
        uint256 g = f | 1;
        uint256 h = g + c;
        if (depth == 0) {
            return h;
        }
        uint256 inner = odd(depth - 1);
        return inner + h - g + f - e + d - c + b - a;
    }

    function odd(uint256 depth) internal pure returns (uint256) {
        uint256 a = depth + 2;
        uint256 b = a * 5;
        uint256 c = b ^ depth;
        uint256 d = c + a;
        uint256 e = d * 3;
        uint256 f = e - b;
        uint256 g = f | 3;
        uint256 h = g + c;
        if (depth == 0) {
            return h;
        }
        uint256 inner = even(depth - 1);
        return inner + h - g + f - e + d - c + b - a;
    }

    function main(uint256 depth) external pure returns (uint256) {
        return even(depth);
    }
}
