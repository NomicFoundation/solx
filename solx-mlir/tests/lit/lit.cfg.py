import os
import lit.formats

config.name = "solx-mlir"
config.test_format = lit.formats.ShTest(True)
config.suffixes = [".sol"]
config.excludes = ["Inputs"]

config_dir = os.path.dirname(os.path.abspath(__file__))
solx_root = os.path.normpath(os.path.join(config_dir, "..", "..", ".."))
solx_bin_dir = os.path.join(
    solx_root,
    "target",
    os.environ.get("SOLX_LIT_TARGET", ""),
    os.environ.get("SOLX_LIT_PROFILE", "debug"),
)

config.environment["PATH"] = os.pathsep.join(
    [solx_bin_dir, os.environ.get("PATH", "")]
)

solidity_tests_dir = os.path.join(solx_root, "tests", "solx-tester", "solidity")

config.substitutions.append(
    ("%constant_folding", os.path.join(solidity_tests_dir, "compiler", "optimization", "constant_folding").replace("\\", "/"))
)
config.substitutions.append(
    ("%evaluation_order", os.path.join(solidity_tests_dir, "language", "expression", "evaluation_order").replace("\\", "/"))
)
config.substitutions.append(
    ("%initialization_order", os.path.join(solidity_tests_dir, "language", "contract", "constructor", "initialization_order").replace("\\", "/"))
)
config.substitutions.append(
    ("%for_loop", os.path.join(solidity_tests_dir, "language", "expression", "control_structure", "for").replace("\\", "/"))
)
config.substitutions.append(
    ("%module_qualifier", os.path.join(solidity_tests_dir, "language", "source_unit", "import", "module_qualifier").replace("\\", "/"))
)
config.substitutions.append(
    ("%qualified_type_name", os.path.join(solidity_tests_dir, "language", "source_unit", "import", "qualified_type_name").replace("\\", "/"))
)
config.substitutions.append(
    ("%qualified_external_call", os.path.join(solidity_tests_dir, "language", "contract", "library", "qualified_external_call").replace("\\", "/"))
)

config.test_source_root = config_dir
config.test_exec_root = os.path.join(config_dir, "Output")
