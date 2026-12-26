target datalayout = "E-p:256:256-i256:256:256-S256-a:256:256"
target triple = "evm-unknown-unknown"

define void @f() noreturn {
entry:
  %x = call preserve_mostcc i256 @g(i256 1)
  store i256 %x, ptr addrspace(1) null, align 32
  call void @llvm.evm.return(ptr addrspace(1) null, i256 32)
  unreachable
}

define preserve_mostcc i256 @g(i256 %a) noinline {
  %b = add i256 %a, 1
  ret i256 %b
}

declare void @llvm.evm.return(ptr addrspace(1), i256)
