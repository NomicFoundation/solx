//! { "modes": [ "E" ], "cases": [ {
//!     "name": "scalar",
//!     "inputs": [ { "method": "scalar", "calldata": [] } ],
//!     "expected": [ "2", "21" ]
//! }, {
//!     "name": "compound",
//!     "inputs": [ { "method": "compound", "calldata": [] } ],
//!     "expected": [ "5", "21" ]
//! }, {
//!     "name": "destructure",
//!     "inputs": [ { "method": "destructure", "calldata": [] } ],
//!     "expected": [ "40", "50", "4512" ]
//! }, {
//!     "name": "tuple_store",
//!     "inputs": [ { "method": "tupleStore", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "memory_copy",
//!     "inputs": [ { "method": "memoryCopy", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "destructure_copy",
//!     "inputs": [ { "method": "destructureCopy", "calldata": [] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "revert_order",
//!     "inputs": [ { "method": "revertOrder", "calldata": [ "2" ] } ],
//!     "expected": { "return_data": [], "exception": true }
//! }, {
//!     "name": "mixed_copy",
//!     "inputs": [ { "method": "mixedCopy", "calldata": [] } ],
//!     "expected": [ "99", "1" ]
//! }, {
//!     "name": "copy_order",
//!     "inputs": [ { "method": "copyOrder", "calldata": [] } ],
//!     "expected": [ "1" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    struct Flag { bool value; }

    uint256 sequence;
    mapping(uint256 => uint256) values;
    uint256[] stored;
    uint256[][] copied;
    uint256[] other;

    function leftIndex() internal returns (uint256) {
        sequence = sequence * 10 + 1;
        return 1;
    }

    function rightValue() internal returns (uint256) {
        sequence = sequence * 10 + 2;
        return 2;
    }

    function leftFirst() internal returns (uint256) {
        sequence = sequence * 10 + 1;
        return 1;
    }

    function leftSecond() internal returns (uint256) {
        sequence = sequence * 10 + 2;
        return 2;
    }

    function rightFirst() internal returns (uint256) {
        sequence = sequence * 10 + 4;
        return 40;
    }

    function rightSecond() internal returns (uint256) {
        sequence = sequence * 10 + 5;
        return 50;
    }

    function overwriteStored() internal returns (uint256) {
        stored[0] = 99;
        return 0;
    }

    function reverting() internal pure returns (uint256) {
        revert("left");
    }

    function scalar() public returns (uint256, uint256) {
        sequence = 0;
        values[leftIndex()] = rightValue();
        return (values[1], sequence);
    }

    function compound() public returns (uint256, uint256) {
        values[1] = 3;
        sequence = 0;
        values[leftIndex()] += rightValue();
        return (values[1], sequence);
    }

    function destructure() public returns (uint256, uint256, uint256) {
        sequence = 0;
        (values[leftFirst()], values[leftSecond()]) = (rightFirst(), rightSecond());
        return (values[1], values[2], sequence);
    }

    function tupleStore() public pure returns (uint256) {
        uint256 value;
        (value, value) = (1, 2);
        return value;
    }

    function memoryCopy() public returns (uint256) {
        stored.push(1);
        uint256[][] memory copies = new uint256[][](1);
        copies[overwriteStored()] = stored;
        return copies[0][0];
    }

    function destructureCopy() public returns (uint256) {
        stored.push(1);
        uint256[][] memory copies = new uint256[][](1);
        uint256 value;
        (copies[overwriteStored()], value) = (stored, 1);
        return copies[0][0];
    }

    function revertOrder(Flag calldata flag) external pure returns (bool) {
        Flag[] memory flags = new Flag[](1);
        flags[reverting()] = flag;
        return flags[0].value;
    }

    function mixedCopy() public returns (uint256, uint256) {
        stored.push(1);
        copied.push();
        uint256[][] memory copies = new uint256[][](1);
        uint256 value;
        (copied[overwriteStored()], (copies[0], value)) = (stored, (stored, 1));
        return (copied[0][0], copies[0][0]);
    }

    function copyOrder() public returns (bool r) {
        stored.push(1);
        other.push(2);
        uint256[] memory first;
        uint256[] memory second;
        (first, second) = (stored, other);
        assembly { r := lt(first, second) }
    }
}
