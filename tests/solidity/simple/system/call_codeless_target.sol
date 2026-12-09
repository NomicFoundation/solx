//! { "cases": [ {
//!     "name": "with_return_data",
//!     "inputs": [
//!         {
//!             "method": "withReturnData",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": {
//!         "return_data": [
//!         ],
//!         "exception": true
//!     }
//! }, {
//!     "name": "without_return_data",
//!     "inputs": [
//!         {
//!             "method": "withoutReturnData",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": {
//!         "return_data": [
//!         ],
//!         "exception": true
//!     }
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

interface IValue {
    function get() external returns (uint256);
}

interface IPing {
    function ping() external;
}

// A high-level call to a code-less target must fail at every version. Since
// 0.8.10 solc skips the existence check when return data is expected, because
// decoding the empty return data reverts anyway. Neither failure happens
// inside the callee. So neither can be caught, and both revert the caller
// with empty data.
contract Test {
    function withReturnData() external returns (uint256) {
        return IValue(address(0xdead)).get();
    }

    function withoutReturnData() external {
        IPing(address(0xdead)).ping();
    }
}
