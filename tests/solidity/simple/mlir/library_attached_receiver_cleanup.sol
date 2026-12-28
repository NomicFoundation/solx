//! { "cases": [ {
//!     "name": "unsigned_receiver",
//!     "inputs": [ { "method": "unsignedReceiver", "calldata": [ "0x1ff" ] } ],
//!     "expected": [ "0xff" ]
//! }, {
//!     "name": "address_receiver",
//!     "inputs": [ { "method": "addressReceiver", "calldata": [ "0x10000000000000000000000000000000000000001" ] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "contract_receiver",
//!     "inputs": [ { "method": "contractReceiver", "calldata": [ "0x10000000000000000000000000000000000000001" ] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "signed_receiver",
//!     "inputs": [ { "method": "signedReceiver", "calldata": [ "0x1ff" ] } ],
//!     "expected": [ "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff" ]
//! }, {
//!     "name": "bytes_receiver",
//!     "inputs": [ { "method": "bytesReceiver", "calldata": [ "0x1122334455667788990011223344556677889900112233445566778899001122" ] } ],
//!     "expected": [ "0x1122334400000000000000000000000000000000000000000000000000000000" ]
//! }, {
//!     "name": "bool_receiver",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "boolReceiver", "calldata": [ "2" ] } ],
//!     "expected": [ "1" ]
//! }, {
//!     "name": "function_pointer_receiver",
//!     "modes": [ "E" ],
//!     "inputs": [ { "method": "functionPointerReceiver", "calldata": [ "0x10000000000000000" ] } ],
//!     "expected": [ "0" ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

library L {
    function raw(uint8 self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(address self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(Test self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(int8 self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(bytes4 self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(bool self) internal pure returns (uint256 r) {
        assembly { r := self }
    }

    function raw(function(uint256) internal pure returns (uint256) self)
        internal
        pure
        returns (uint256 r)
    {
        assembly { r := self }
    }
}

contract Test {
    using L for uint8;
    using L for address;
    using L for Test;
    using L for int8;
    using L for bytes4;
    using L for bool;
    using L for function(uint256) internal pure returns (uint256);

    function unsignedReceiver(uint256 x) public pure returns (uint256) {
        return uint8(x).raw();
    }

    function addressReceiver(uint256 x) public pure returns (uint256) {
        return address(uint160(x)).raw();
    }

    function contractReceiver(uint256 x) public pure returns (uint256) {
        return Test(address(uint160(x))).raw();
    }

    function signedReceiver(int256 x) public pure returns (uint256) {
        return int8(x).raw();
    }

    function bytesReceiver(bytes32 x) public pure returns (uint256) {
        return bytes4(x).raw();
    }

    function boolReceiver(uint256 x) public pure returns (uint256) {
        bool b;
        assembly { b := x }
        return b.raw();
    }

    function identity(uint256 x) internal pure returns (uint256) {
        return x;
    }

    function functionPointerReceiver(uint256 x) public pure returns (uint256) {
        function(uint256) internal pure returns (uint256) f = identity;
        assembly { f := or(f, x) }
        return f.raw() >> 64;
    }
}
