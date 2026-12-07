;! { "cases": [ {
;!     "name": "zero_is_width",
;!     "inputs": [
;!         {
;!             "method": "#fallback",
;!             "calldata": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000000"
;!             ]
;!         }
;!     ],
;!     "expected": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000020"
;!     ]
;! }, {
;!     "name": "lowest_bit",
;!     "inputs": [
;!         {
;!             "method": "#fallback",
;!             "calldata": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000001"
;!             ]
;!         }
;!     ],
;!     "expected": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000000"
;!     ]
;! }, {
;!     "name": "bit_four",
;!     "inputs": [
;!         {
;!             "method": "#fallback",
;!             "calldata": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000010"
;!             ]
;!         }
;!     ],
;!     "expected": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000004"
;!     ]
;! }, {
;!     "name": "top_bit",
;!     "inputs": [
;!         {
;!             "method": "#fallback",
;!             "calldata": [
;!                "0x0000000000000000000000000000000000000000000000000000000080000000"
;!             ]
;!         }
;!     ],
;!     "expected": [
;!                "0x000000000000000000000000000000000000000000000000000000000000001f"
;!     ]
;! }, {
;!     "name": "truncated_away",
;!     "inputs": [
;!         {
;!             "method": "#fallback",
;!             "calldata": [
;!                "0x0000000000000000000000000000000000000000000000000000000100000000"
;!             ]
;!         }
;!     ],
;!     "expected": [
;!                "0x0000000000000000000000000000000000000000000000000000000000000020"
;!     ]
;! } ] }

; A narrow cttz must not be lowered through a de Bruijn table load, because
; the EVM back end has no ConstantPool lowering. Regression test for
; https://github.com/NomicFoundation/solx/issues/1003.

target datalayout = "E-p:256:256-i256:256:256-S256-a:256:256"
target triple = "evm-unknown-unknown"

define i256 @__entry() noreturn {
runtime:
  %val = load i256, ptr addrspace(2) null, align 32
  %narrow = trunc i256 %val to i32
  %res = call i32 @llvm.cttz.i32(i32 %narrow, i1 false)
  %wide = zext i32 %res to i256
  store i256 %wide, ptr addrspace(1) null, align 32
  call void @llvm.evm.return(ptr addrspace(1) null, i256 32)
  unreachable
}

declare i32 @llvm.cttz.i32(i32, i1)
declare void @llvm.evm.return(ptr addrspace(1), i256)
