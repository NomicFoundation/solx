//! { "modes": [ "E" ], "cases": [ {
//!     "name": "receiver",
//!     "inputs": [ { "method": "receiver", "calldata": [] } ],
//!     "expected": [ "12", "21" ]
//! }, {
//!     "name": "library_receiver_calldata",
//!     "inputs": [ { "method": "libraryReceiverCalldata", "calldata": [ "0x20", "1", "0xffffffff" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "library_receiver_storage",
//!     "inputs": [ { "method": "libraryReceiverStorage", "calldata": [] } ],
//!     "expected": [ "1" ]
//! } ], "libraries": { "attached_call.sol": { "Linked": "Linked" } } }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

library Pairs {
    function pair(uint256 x, uint256 y) internal pure returns (uint256) {
        return x * 10 + y;
    }
}

library Linked {
    function size(string[] calldata self, uint256) public pure returns (uint256) {
        return self.length;
    }

    function count(uint256[] memory self, uint256) public pure returns (uint256) {
        return self.length;
    }
}

contract Test {
    using Pairs for *;
    using Linked for *;

    uint256 order;
    uint256[] stored;

    function t(uint256 n) internal returns (uint256) {
        order = order * 10 + n;
        return n;
    }

    function fail() internal pure returns (uint256) {
        revert("fail");
    }

    function grow() internal returns (uint256) {
        stored.push(7);
        return 0;
    }

    function receiver() public returns (uint256, uint256) {
        order = 0;
        uint256 result = t(1).pair(t(2));
        return (result, order);
    }

    function libraryReceiverCalldata(string[] calldata values) public pure returns (uint256) {
        return values.size(fail());
    }

    function libraryReceiverStorage() public returns (uint256) {
        delete stored;
        stored.push(1);
        return stored.count(grow());
    }
}
