//! { "cases": [ {
//!     "name": "default",
//!     "inputs": [
//!         {
//!             "method": "main",
//!             "calldata": [
//!             ]
//!         }
//!     ],
//!     "expected": [
//!         "1"
//!     ]
//! } ] }

// SPDX-License-Identifier: MIT

pragma solidity >=0.8.26;

// A parenthesized custom error in require must revert with the error's own
// data, exactly like the unparenthesized form.
contract Test {
    error E(uint256 code);

    function boom() external pure {
        require(false, (E(7)));
    }

    function main() external returns (uint256 result) {
        try this.boom() {
            result = 0;
        } catch (bytes memory data) {
            result = (data.length == 36 && bytes4(data) == E.selector
                && uint8(data[35]) == 7) ? 1 : 0;
        }
    }
}
