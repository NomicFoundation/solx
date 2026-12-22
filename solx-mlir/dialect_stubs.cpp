/*
 * C wrappers for Sol and Yul dialect attribute and type creation and
 * inspection, and for the debug-info builders the C API lacks: a location
 * over a uniqued file name, a subprogram with `DIFlags`, and the DWARF
 * version flag.
 *
 * The Sol dialect's C API (mlir-c/Dialect/Sol.h) does not expose
 * constructors for several attributes (e.g. ContractKindAttr,
 * StateMutabilityAttr) or types (e.g. PointerType, AddressType,
 * ContractType) or the Yul dialect's PtrType, nor kind predicates and
 * accessors over them. These thin wrappers call the generated C++
 * methods via extern "C" linkage so Rust can reach them through FFI.
 *
 * The LLVM IR translation is wrapped too: the C API library that exports
 * it links the translation of every upstream dialect.
 */

#include "mlir/Dialect/Sol/DebugInfo.h"
#include "mlir/Dialect/Sol/Sol.h"
#include "mlir/Dialect/Yul/Yul.h"
#include "mlir/IR/BuiltinTypes.h"
#include "mlir/IR/MLIRContext.h"
#include "mlir-c/BuiltinAttributes.h"
#include "mlir-c/IR.h"
#include "mlir/CAPI/IR.h"
#include "mlir/Target/LLVMIR/Export.h"
#include "llvm-c/Core.h"
#include "llvm/ADT/APInt.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/ADT/SmallVector.h"
#include "llvm/IR/LLVMContext.h"
#include "llvm/IR/Module.h"

#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <optional>

extern "C" {

MlirAttribute solxCreateContractKindAttr(MlirContext ctx, uint32_t kind) {
    if (kind > 2) abort();
    auto *context = unwrap(ctx);
    auto attr = mlir::sol::ContractKindAttr::get(
        context, static_cast<mlir::sol::ContractKind>(kind));
    return wrap(attr);
}

MlirAttribute solxCreateStateMutabilityAttr(MlirContext ctx, uint32_t mutability) {
    if (mutability > 3) abort();
    auto *context = unwrap(ctx);
    auto attr = mlir::sol::StateMutabilityAttr::get(
        context, static_cast<mlir::sol::StateMutability>(mutability));
    return wrap(attr);
}

MlirAttribute solxCreateFunctionKindAttr(MlirContext ctx, uint32_t kind) {
    if (kind > 3) abort();
    auto *context = unwrap(ctx);
    auto attr = mlir::sol::FunctionKindAttr::get(
        context, static_cast<mlir::sol::FunctionKind>(kind));
    return wrap(attr);
}

MlirAttribute solxCreateEvmVersionAttr(MlirContext ctx, uint32_t version) {
    if (!mlir::sol::symbolizeEvmVersion(version)) abort();
    auto *context = unwrap(ctx);
    auto attr = mlir::sol::EvmVersionAttr::get(
        context, static_cast<mlir::sol::EvmVersion>(version));
    return wrap(attr);
}

MlirAttribute solxCreateRevertStringsAttr(MlirContext ctx, uint32_t revertStrings) {
    if (revertStrings > 3) abort();
    auto *context = unwrap(ctx);
    auto attr = mlir::sol::RevertStringsAttr::get(
        context, static_cast<mlir::sol::RevertStrings>(revertStrings));
    return wrap(attr);
}

MlirAttribute solxCreateIntegerAttr(MlirType ty, bool isNegative,
                                    size_t numWords, const uint64_t *magnitude) {
    unsigned bitWidth = unwrap(ty).getIntOrFloatBitWidth();
    llvm::APInt value = numWords == 0
        ? llvm::APInt::getZero(bitWidth)
        : llvm::APInt(bitWidth, llvm::ArrayRef<uint64_t>(magnitude, numWords));
    if (isNegative) value.negate();
    return mlirIntegerAttrGetFromWords(ty, value.getNumWords(), value.getRawData());
}

MlirType solxCreatePointerType(MlirContext ctx, MlirType elementType, uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    auto elemType = unwrap(elementType);
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    return wrap(mlir::sol::PointerType::get(context, elemType, location));
}

MlirType solxCreateAddressType(MlirContext ctx, bool payable) {
    auto *context = unwrap(ctx);
    return wrap(mlir::sol::AddressType::get(context, payable));
}

MlirType solxCreateContractType(MlirContext ctx, const char *name_ptr,
                                size_t name_len, bool payable) {
    auto *context = unwrap(ctx);
    llvm::StringRef name(name_ptr, name_len);
    return wrap(mlir::sol::ContractType::get(context, name, payable));
}

MlirType solxCreateStringType(MlirContext ctx, uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    return wrap(mlir::sol::StringType::get(context, location));
}

MlirType solxCreateByteType(MlirContext ctx) {
    return wrap(mlir::sol::ByteType::get(unwrap(ctx)));
}

MlirType solxCreateFixedBytesType(MlirContext ctx, uint32_t size) {
    auto *context = unwrap(ctx);
    return wrap(mlir::sol::FixedBytesType::get(context, size));
}

MlirType solxCreateDynamicArrayType(MlirContext ctx, MlirType elementType,
                                    uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    return wrap(mlir::sol::ArrayType::get(context, std::nullopt, unwrap(elementType), location));
}

MlirType solxCreateFixedArrayType(MlirContext ctx, const uint64_t *size, MlirType elementType,
                                  uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    llvm::APInt sizeValue(256, llvm::ArrayRef<uint64_t>(size, 4));
    return wrap(mlir::sol::ArrayType::get(context, sizeValue, unwrap(elementType), location));
}

MlirType solxCreateMappingType(MlirContext ctx, MlirType keyType, MlirType valType) {
    auto *context = unwrap(ctx);
    return wrap(mlir::sol::MappingType::get(context, unwrap(keyType), unwrap(valType)));
}

MlirType solxCreateStructType(MlirContext ctx, const MlirType *member_types,
                              size_t member_count, uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    llvm::SmallVector<mlir::Type> members;
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    return wrap(mlir::sol::StructType::get(context, unwrapList(member_count, member_types, members), location));
}

MlirType solxCreateIdentifiedStructType(MlirContext ctx, const char *name_ptr,
                                        size_t name_len, uint32_t dataLocation) {
    if (dataLocation > 5) abort();
    auto *context = unwrap(ctx);
    llvm::StringRef name(name_ptr, name_len);
    auto location = static_cast<mlir::sol::DataLocation>(dataLocation);
    return wrap(mlir::sol::StructType::getIdentified(context, name, location));
}

MlirType solxCreateEnumType(MlirContext ctx, uint32_t max) {
    auto *context = unwrap(ctx);
    return wrap(mlir::sol::EnumType::get(context, max));
}

MlirType solxCreateFuncRefType(MlirContext ctx, MlirType signature, uint32_t kind) {
    auto *context = unwrap(ctx);
    auto functionType = mlir::cast<mlir::FunctionType>(unwrap(signature));
    switch (kind) {
    case 0:
        return wrap(mlir::sol::FuncRefType::get(context, functionType));
    case 1:
        return wrap(mlir::sol::ExtFuncRefType::get(context, functionType));
    default:
        abort();
    }
}

void solxStructTypeSetBody(MlirType ty, const MlirType *member_types,
                           size_t member_count) {
    llvm::SmallVector<mlir::Type> members;
    auto body = unwrapList(member_count, member_types, members);
    if (mlir::failed(mlir::cast<mlir::sol::StructType>(unwrap(ty)).setBody(body))) abort();
}

MlirType solxCreateYulPtrType(MlirContext ctx) {
    return wrap(mlir::yul::PtrType::get(unwrap(ctx)));
}

bool solxIsAddressType(MlirType ty) {
    return mlir::isa<mlir::sol::AddressType>(unwrap(ty));
}

bool solxIsContractType(MlirType ty) {
    return mlir::isa<mlir::sol::ContractType>(unwrap(ty));
}

bool solxIsEnumType(MlirType ty) {
    return mlir::isa<mlir::sol::EnumType>(unwrap(ty));
}

uint32_t solxEnumTypeMax(MlirType ty) {
    return mlir::cast<mlir::sol::EnumType>(unwrap(ty)).getMax();
}

bool solxIsStringType(MlirType ty) {
    return mlir::isa<mlir::sol::StringType>(unwrap(ty));
}

bool solxIsBytesLikeType(MlirType ty) {
    return mlir::sol::isBytesLikeType(unwrap(ty));
}

uint32_t solxBytesLikeTypeWidth(MlirType ty) {
    return mlir::sol::getNumBytes(unwrap(ty));
}

bool solxIsFuncRefType(MlirType ty) {
    return mlir::isa<mlir::sol::FuncRefType>(unwrap(ty));
}

bool solxIsExtFuncRefType(MlirType ty) {
    return mlir::isa<mlir::sol::ExtFuncRefType>(unwrap(ty));
}

bool solxIsScalarType(MlirType ty) {
    return mlir::sol::isScalar(unwrap(ty));
}

bool solxIsPointerType(MlirType ty) {
    return mlir::isa<mlir::sol::PointerType>(unwrap(ty));
}

bool solxStructTypeIsOpaque(MlirType ty) {
    return mlir::cast<mlir::sol::StructType>(unwrap(ty)).isOpaque();
}

uint32_t solxTypeDataLocation(MlirType ty) {
    return static_cast<uint32_t>(mlir::sol::getDataLocation(unwrap(ty)));
}

MlirLocation solxCreateFileLineColLoc(MlirAttribute fileName, uint32_t line,
                                      uint32_t column) {
    return wrap(mlir::Location(mlir::FileLineColLoc::get(
        mlir::cast<mlir::StringAttr>(unwrap(fileName)), line, column)));
}

MlirLocation solxFuseSubprogram(MlirAttribute compileUnit,
                                const char *name_ptr, size_t name_len,
                                MlirLocation location, bool artificial) {
    llvm::StringRef name(name_ptr, name_len);
    return wrap(mlir::evm::fuseSubprogram(
        mlir::cast<mlir::LLVM::DICompileUnitAttr>(unwrap(compileUnit)), name,
        unwrap(location),
        artificial ? mlir::LLVM::DIFlags::Artificial : mlir::LLVM::DIFlags::Zero));
}

MlirAttribute solxCreateDwarfVersionFlagAttr(MlirContext ctx,
                                             uint32_t version) {
    auto *context = unwrap(ctx);
    return wrap(mlir::LLVM::ModuleFlagAttr::get(
        context, mlir::LLVM::ModFlagBehavior::Warning,
        mlir::StringAttr::get(context, "Dwarf Version"),
        mlir::IntegerAttr::get(mlir::IntegerType::get(context, 32), version)));
}

LLVMModuleRef solxTranslateModuleToLLVMIR(MlirOperation module,
                                          LLVMContextRef context) {
    return llvm::wrap(
        mlir::translateModuleToLLVMIR(unwrap(module), *llvm::unwrap(context))
            .release());
}

} /* extern "C" */
