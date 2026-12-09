// SPDX-License-Identifier: MIT

pragma solidity ^0.8.28;

contract TransientReference {
    struct State {
        uint256 value;
    }

    State transient state;
}
