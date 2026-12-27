//! {
//!     "modes": [
//!         "E"
//!     ],
//!     "cases": [
//!         {
//!             "name": "storage_pointer",
//!             "inputs": [
//!                 {
//!                     "method": "freeze(uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "7"
//!                     ],
//!                     "expected": []
//!                 },
//!                 {
//!                     "method": "set_balance(uint256,uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "7",
//!                         "2989"
//!                     ],
//!                     "expected": []
//!                 },
//!                 {
//!                     "method": "owner()",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [],
//!                     "expected": [
//!                         "0xa11ce"
//!                     ]
//!                 },
//!                 {
//!                     "method": "accounts(uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "7"
//!                     ],
//!                     "expected": [
//!                         "2989",
//!                         "1"
//!                     ]
//!                 }
//!             ]
//!         },
//!         {
//!             "name": "value",
//!             "inputs": [
//!                 {
//!                     "method": "value(uint256)",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [
//!                         "1"
//!                     ],
//!                     "expected": [
//!                         "2"
//!                     ]
//!                 }
//!             ]
//!         },
//!         {
//!             "name": "assigned_after_body",
//!             "inputs": [
//!                 {
//!                     "method": "assigned_after_body()",
//!                     "caller": "0x1212121212121212121212121212120000000012",
//!                     "calldata": [],
//!                     "expected": [
//!                         "11"
//!                     ]
//!                 }
//!             ]
//!         }
//!     ]
//! }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.0;

contract Test {
    struct Account {
        uint256 balance;
        bool frozen;
    }

    address public owner = address(0xA11CE);
    mapping(uint256 => Account) public accounts;

    modifier pick(Account storage) {
        _;
    }

    modifier unless_frozen(uint256 id) {
        if (!accounts[id].frozen) _;
    }

    modifier forward(uint256) {
        _;
    }

    modifier never() {
        if (false) _;
    }

    modifier twice() {
        _;
        _;
    }

    modifier when(bool condition) {
        if (condition) _;
    }

    function account(uint256 id) internal view pick(a = accounts[id]) unless_frozen(id) returns (Account storage a) {}

    function freeze(uint256 id) external {
        accounts[id].frozen = true;
    }

    function set_balance(uint256 id, uint256 balance) external {
        account(id).balance = balance;
    }

    function value(uint256 x) external pure forward(r = x + 1) never returns (uint256 r) {
        r += 1000;
    }

    function assigned_after_body() external pure twice when((r += 1) == 1) returns (uint256 r) {
        r *= 10;
    }
}
