//! { "cases": [ {
//!     "name": "function_pointer_address",
//!     "inputs": [ { "method": "functionPointerAddress", "calldata": [ "0x10000000000000000000000000000000000000001" ] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "selector_word",
//!     "inputs": [ { "method": "selectorWord", "calldata": [] } ],
//!     "expected": [ "0x26121ff000000000000000000000000000000000000000000000000000000000" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    function g() external pure {}

    function functionPointerAddress(uint256 x) public pure returns (uint256 r) {
        address a = Test(address(uint160(x))).g.address;
        assembly { r := a }
    }

    function selectorWord() public pure returns (bytes32 r) {
        bytes memory b = abi.encodeWithSelector(bytes4(keccak256("f()")));
        assembly { r := mload(add(b, 32)) }
    }
}
