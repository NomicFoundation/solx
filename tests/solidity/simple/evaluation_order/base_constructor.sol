//! { "modes": [ "E" ], "cases": [ {
//!     "name": "arguments",
//!     "inputs": [ { "method": "order", "calldata": [] } ],
//!     "expected": [ "21" ]
//! }, {
//!     "name": "inheritance_list",
//!     "inputs": [ { "method": "listed", "calldata": [] } ],
//!     "expected": { "return_data": [ "0x002ff06700000000000000000000000000000000000000000000000000000000", "0x0000000200000000000000000000000000000000000000000000000000000000" ], "exception": true }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

error E(uint256);

function r(uint256 n) pure returns (uint256) {
    revert E(n);
}

abstract contract Recorder {
    uint256 public order;

    function t(uint256 n) internal returns (uint256) {
        order = order * 10 + n;
        return n;
    }
}

abstract contract First is Recorder {
    constructor(uint256) {}
}

abstract contract Second is Recorder {
    constructor(uint256) {}
}

abstract contract Middle is Second {
    constructor() Second(t(2)) {}
}

abstract contract Listing is Second(r(2)) {}

contract Listed is First(r(1)), Listing {}

contract Test is First, Middle {
    constructor() First(t(1)) Middle() {}

    function listed() external {
        new Listed();
    }
}
