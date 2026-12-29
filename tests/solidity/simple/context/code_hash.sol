//! { "cases": [ {
//!     "name": "caller",
//!     "inputs": [ { "method": "caller", "calldata": [] } ],
//!     "expected": [ "0xc5d2460100000000000000000000000000000000000000000000000000000000" ]
//! }, {
//!     "name": "self",
//!     "inputs": [ { "method": "self", "calldata": [] } ],
//!     "expected": [ "1" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    function caller() public view returns (bytes4) {
        return bytes4(msg.sender.codehash);
    }

    function self() public view returns (bool) {
        return bytes4(address(this).codehash) == bytes4(keccak256(address(this).code));
    }
}
