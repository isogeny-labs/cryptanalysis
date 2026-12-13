#!/usr/bin/env python3
"""Recover one signed P-224 image without retained target candidates.

The producer has three stages:

``emit``
    Rebuild the regression target and translated-neighbor Tian systems from
    source coordinates and write fresh symmetric Julia/Nemo programs.
``run``
    Execute those programs under an explicitly supplied Julia project.
``verify``
    Decode the fresh degree-two roots, replay the exact equations and
    destination arithmetic, select the target sign with ``-pi(P)``, and run
    the frozen mutations.

The target and neighbor are fixed by
``P224_SOURCE_ONLY_SYMMETRIC_RECOVERY_PROTOCOL.md``.  In particular, no
retained target basis, root transcript, or divisor candidate is accepted as
an input.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import platform
import re
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).parents[1]
TARGET = "two_P_plus_R"
NEIGHBOR = "P_plus_R"
NAMES = (TARGET, NEIGHBOR)


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


systems = load_module(
    "p224_interpolation_systems_for_source_only_recovery",
    ROOT / "src" / "p224_interpolation_systems.py",
)
symmetric = load_module(
    "p224_symmetric_divisor_groebner_for_source_only_recovery",
    ROOT / "src" / "p224_symmetric_divisor_groebner.py",
)
basis = load_module(
    "p224_basis_homomorphism_for_source_only_recovery",
    ROOT / "src" / "p224_basis_homomorphism.py",
)

additive = systems.additive
lift = systems.lift
bridge = systems.bridge
ordered = systems.groebner
km = basis.km
ft = bridge.ft


EXPECTED_INPUT_SHA256 = {
    "p224_destination_weil_bridge.json":
        "84e735cbe747a38d2948f810051eb6faaa921412f84bc07ea3f294376d768c84",
    "p224_additive_source_fixtures.json":
        "ba474a51272c9733e0a454e3221877128518ac55baaa00e67249adb369e47d00",
    "p224_additive_tian_systems.json":
        "9279fbae2d33a4a3ca70743f5d2b478e53f8e1807bb8b016e145f15059ac642e",
    "p224_additive_root_p.json":
        "9f428e22deb85b793f998a1429451070496749a494cb1bb18cdb1056c3e0279e",
    "p224_interpolation_source_fixtures.json":
        "8d87ac16a0f1af293acc193ab5e58c372ab3ee96fdb59897957497b185aa7326",
    "p224_interpolation_status.json":
        "7a3e0e7a9b72ac46d3735263656f3e85778136399b770489a86078d881c2a7d9",
    "p224_interpolation_tian_systems.json":
        "e90ebfe65e4d00e5ddddb60f1c03cc15c6d1ef885f33981a73702bb5fdab184c",
    "p224_basis_homomorphism.json":
        "45ca874e689680c8ca621f09f0a451be90a09f03644a5e8a63d58670d466ddc9",
    "p224_signed_orientation.json":
        "d65b5be555ccd27f79015e1a6e1292bb14c9659a26d56d5c9dfce228c32456c6",
    "P224_GENERIC_TWO_LIFT_PROTOCOL.md":
        "c84de22c6231888eaf8cccf9653f30fa3dca284c22ac53d2113fd10879e954e0",
    "P224_ANCHORED_KUMMER_SIGN_PROTOCOL.md":
        "14d6aa0ac8605719ab8fbe992e49142a2632b809175e7e17dc7aea3c2918452a",
    "p224_symmetric_divisor_groebner.py":
        "fe26e8971504b714916ca25e65cea8addad6f4650892c7260f6958a860683e96",
    "P224_SOURCE_ONLY_SYMMETRIC_RECOVERY_PROTOCOL.md":
        "49699beac7019548b647bacab1a3866b0fb13575114144b1813f5251d29f8ec3",
}

FORBIDDEN_TARGET_INPUTS = {
    "p224_interpolation_root_two_p_plus_r.json",
    "p224_interpolation_destination_orientation.json",
    "p224_rational_translated_atlas.json",
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def json_digest(value) -> str:
    payload = json.dumps(value, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(payload.encode()).hexdigest()


def atomic_write(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(text)
    temporary.replace(path)


def atomic_json(path: Path, value):
    atomic_write(path, json.dumps(value, indent=2, sort_keys=True) + "\n")


def reject_forbidden_input(path: Path):
    name = path.name
    if (
        name in FORBIDDEN_TARGET_INPUTS
        or name.endswith(".roots.log")
        or name.endswith(".basis.txt")
    ):
        raise ValueError(f"forbidden retained target input: {path}")


def input_paths(artifacts_dir: Path):
    return {
        "p224_destination_weil_bridge.json":
            artifacts_dir / "p224_destination_weil_bridge.json",
        "p224_additive_source_fixtures.json":
            artifacts_dir / "p224_additive_source_fixtures.json",
        "p224_additive_tian_systems.json":
            artifacts_dir / "p224_additive_tian_systems.json",
        "p224_additive_root_p.json":
            artifacts_dir / "p224_additive_root_p.json",
        "p224_interpolation_source_fixtures.json":
            artifacts_dir / "p224_interpolation_source_fixtures.json",
        "p224_interpolation_status.json":
            artifacts_dir / "p224_interpolation_status.json",
        "p224_interpolation_tian_systems.json":
            artifacts_dir / "p224_interpolation_tian_systems.json",
        "p224_basis_homomorphism.json":
            artifacts_dir / "p224_basis_homomorphism.json",
        "p224_signed_orientation.json":
            artifacts_dir / "p224_signed_orientation.json",
        "P224_GENERIC_TWO_LIFT_PROTOCOL.md": ROOT / "P224_GENERIC_TWO_LIFT_PROTOCOL.md",
        "P224_ANCHORED_KUMMER_SIGN_PROTOCOL.md":
            ROOT / "P224_ANCHORED_KUMMER_SIGN_PROTOCOL.md",
        "p224_symmetric_divisor_groebner.py":
            ROOT / "src" / "p224_symmetric_divisor_groebner.py",
        "P224_SOURCE_ONLY_SYMMETRIC_RECOVERY_PROTOCOL.md":
            ROOT / "P224_SOURCE_ONLY_SYMMETRIC_RECOVERY_PROTOCOL.md",
    }


def validate_inputs(artifacts_dir: Path):
    paths = input_paths(artifacts_dir)
    observed = {name: sha256(path) for name, path in paths.items()}
    if observed != EXPECTED_INPUT_SHA256:
        changed = {
            name: {"expected": EXPECTED_INPUT_SHA256.get(name), "observed": digest}
            for name, digest in observed.items()
            if EXPECTED_INPUT_SHA256.get(name) != digest
        }
        raise ValueError(f"source-only recovery input drift: {changed}")
    return paths, observed


def fixture_row(payload, name):
    row = next((row for row in payload.get("fixtures", []) if row.get("name") == name), None)
    if row is None:
        raise ValueError(f"missing source fixture {name}")
    encoded = row.get("source_argument")
    if row.get("source_argument_sha256") != json_digest(encoded):
        raise ValueError(f"source fixture digest mismatch for {name}")
    if row.get("map_evaluator_input") != "source_argument coordinates only":
        raise ValueError(f"source fixture {name} is not coordinate-only")
    return row


def validate_source_identity(shared, source_json, additive_path: Path):
    target_row = fixture_row(source_json, TARGET)
    neighbor_row = fixture_row(source_json, NEIGHBOR)
    additive_json = json.loads(additive_path.read_text())
    if (
        additive_json.get("format") != "nist-p224-additive-source-fixtures-v1"
        or additive_json.get("curve") != "P-224"
        or not all(additive_json.get("checks", {}).values())
    ):
        raise ValueError("unqualified additive source fixtures")
    p_row = fixture_row(additive_json, "P")
    target_argument = additive.decode_argument(
        target_row["source_argument"], shared["target"].field
    )
    neighbor_argument = additive.decode_argument(
        neighbor_row["source_argument"], shared["target"].field
    )
    p_argument = additive.decode_argument(
        p_row["source_argument"], shared["target"].field
    )
    a_values = shared["setup"]["a"]
    b_values = shared["setup"]["b"]
    for name, argument in (
        (TARGET, target_argument),
        (NEIGHBOR, neighbor_argument),
        ("P", p_argument),
    ):
        if any(point is None for point in argument):
            raise ValueError(f"{name} contains a source identity coordinate")
        for index, point in enumerate(argument):
            if not ft.nist.point_on_curve(point, a_values[index], b_values[index]):
                raise ValueError(f"{name} source coordinate {index} is off curve")
    recovered_neighbor = ft.add_product(
        target_argument, ft.negate_product(p_argument), a_values
    )
    if recovered_neighbor != neighbor_argument:
        raise ValueError("source coordinate identity two_P_plus_R-P=P_plus_R failed")
    return {
        "target_source_argument_sha256": target_row["source_argument_sha256"],
        "neighbor_source_argument_sha256": neighbor_row["source_argument_sha256"],
        "anchor_source_argument_sha256": p_row["source_argument_sha256"],
        "coordinate_identity": "two_P_plus_R-P=P_plus_R",
        "coordinate_identity_verified": True,
        "construction_scalars_read_by_evaluator": False,
    }


def symmetric_control(system, target, anchor_root_path: Path, basis_path: Path):
    anchor_root = json.loads(anchor_root_path.read_text())
    basis_artifact = json.loads(basis_path.read_text())
    selected = next(
        row["selected_divisor_sha256"]
        for row in basis_artifact["finite_homomorphism_certificate"]["fixtures"]
        if row["name"] == "P"
    )
    orbit = next(
        row
        for row in anchor_root.get("divisor_orbits", [])
        if row.get("divisor_sha256") == selected
    )
    encoded = orbit.get("representative_divisor")
    if json_digest(encoded) != selected:
        raise ValueError("fixed P exporter-control divisor digest mismatch")
    divisor = km.decode_divisor(encoded, target.field)
    target.check(divisor, 3)
    if len(divisor.u) != 4 or len(divisor.v) != 3 or divisor.u[-1] != target.field.one:
        raise ValueError("fixed P exporter control is not a monic affine divisor")
    coordinates = [
        -divisor.u[2],
        divisor.u[1],
        -divisor.u[0],
        *divisor.v,
    ]
    image = [polynomial.evaluate(coordinates + [target.field.zero]) for polynomial in system.h]
    pivot, _, equations = system.equations(image)
    coefficient = (
        system.h[pivot] ** 2 * system.v2**2 * system.discriminant
    ).evaluate(coordinates + [target.field.zero])
    if not coefficient:
        raise ValueError("symmetric exporter control is outside the saturated chart")
    values = coordinates + [coefficient.inverse()]
    lift.require_exact_root(equations, values)
    return equations, values, selected


def julia_string(value: str) -> str:
    return json.dumps(value)


def render_solver(equations, control_equations, control_values, model, basis_path: Path):
    variables = symmetric.VARIABLES
    rendered = [
        ordered.julia_polynomial(polynomial, model, variables)
        for polynomial in equations
    ]
    rendered_control = [
        ordered.julia_polynomial(polynomial, model, variables)
        for polynomial in control_equations
    ]
    rendered_values = [
        ordered.julia_alpha_polynomial(model.encode(value))
        for value in control_values
    ]
    minpoly = ordered.julia_prime_polynomial(model.minpoly)
    names = ",".join(julia_string(variable) for variable in variables)
    assignments = ",".join(variables)
    return "\n".join(
        [
            "using Nemo, Groebner",
            f"p=ZZ({model.prime})",
            'Fp=GF(p)',
            'Ta,z=polynomial_ring(Fp,"z")',
            f'K,a=finite_field({minpoly},"a")',
            f"R,generators=polynomial_ring(K,[{names}],internal_ordering=:degrevlex)",
            f"{assignments}=generators",
            'println("__JULIA_VERSION__")',
            "println(VERSION)",
            'println("__NEMO_VERSION__")',
            "println(pkgversion(Nemo))",
            'println("__GROEBNER_VERSION__")',
            "println(pkgversion(Groebner))",
            "control=[" + ",\n".join(rendered_control) + "]",
            "control_values=[" + ",".join(rendered_values) + "]",
            "@assert all(iszero(evaluate(polynomial,control_values)) for polynomial in control)",
            'println("__CONTROL_OK__")',
            "source=[" + ",\n".join(rendered) + "]",
            'println("__SYSTEM_BEGIN__")',
            "println(length(source))",
            "flush(stdout)",
            "started=time()",
            "G=groebner(source,ordering=DegRevLex())",
            'println("__GB_SECONDS__")',
            "println(time()-started)",
            "Groebner.isgroebner(G;ordering=Groebner.DegRevLex()) || error(\"fresh output is not a Groebner basis\")",
            f"open({julia_string(str(basis_path.resolve()))},\"w\") do io",
            "  for (index,polynomial) in enumerate(G)",
            '    println(io,"G[",index,"]=",polynomial)',
            "  end",
            "end",
            'println("__GB_LENGTH__")',
            "println(length(G))",
            "Q=Groebner.quotient_basis(G;ordering=Groebner.DegRevLex())",
            "n=length(Q)",
            'println("__QUOTIENT_DIMENSION__")',
            "println(n)",
            "n == 2 || error(\"symmetric quotient dimension is not two\")",
            "function quotient_vector(poly)",
            "  nf=Groebner.normalform(G,poly;ordering=Groebner.DegRevLex())",
            "  vector=[zero(K) for _ in 1:n]",
            "  for (monomial,coefficient) in zip(monomials(nf),coefficients(nf))",
            "    index=findfirst(==(monomial),Q)",
            "    index === nothing && error(\"normal form outside quotient basis\")",
            "    vector[index] += coefficient",
            "  end",
            "  return vector",
            "end",
            "function multiplication_matrix(poly)",
            "  matrix=zero_matrix(K,n,n)",
            "  for column in 1:n",
            "    vector=quotient_vector(poly*Q[column])",
            "    for row in 1:n",
            "      matrix[row,column]=vector[row]",
            "    end",
            "  end",
            "  return matrix",
            "end",
            "one_index=findfirst(==(one(R)),Q)",
            "one_index === nothing && error(\"quotient basis omits one\")",
            "variable_vectors=[quotient_vector(variable) for variable in generators]",
            "seed=1",
            "linear_form=sum((K((seed+1)^index)*variable for (index,variable) in enumerate(generators));init=zero(R))",
            "matrix=multiplication_matrix(linear_form)",
            'S,lambda=polynomial_ring(K,"lambda")',
            "polynomial=charpoly(S,matrix)",
            "candidate_roots=roots(polynomial)",
            'println("__CHARPOLY_DEGREE__")',
            "println(degree(polynomial))",
            'println("__SEPARATING_SEED__")',
            "println(seed)",
            "length(candidate_roots) == n || error(\"symmetric roots do not lie in the coefficient field\")",
            "length(unique(candidate_roots)) == n || error(\"linear form does not separate the symmetric roots\")",
            "identity=identity_matrix(K,n)",
            "function evaluate_vector(vector,eigenvector)",
            "  numerator=sum((vector[index]*eigenvector[index] for index in 1:n);init=zero(K))",
            "  return numerator/eigenvector[one_index]",
            "end",
            "function encode(value)",
            "  representative=lift(Ta,value)",
            "  return join([string(lift(ZZ,coeff(representative,index))) for index in 0:5],\",\")",
            "end",
            "root_count=0",
            "for eigenvalue in candidate_roots",
            "  nullity,kernel=nullspace(transpose(matrix)-eigenvalue*identity)",
            "  nullity == 1 || error(\"separating eigenspace is not one-dimensional\")",
            "  eigenvector=[kernel[index,1] for index in 1:n]",
            "  iszero(eigenvector[one_index]) && error(\"evaluation vector vanishes at one\")",
            "  values=[evaluate_vector(vector,eigenvector) for vector in variable_vectors]",
            "  all(iszero(evaluate(polynomial,values)) for polynomial in G) || error(\"root fails fresh basis\")",
            "  root_count += 1",
            '  println("ROOT[",root_count,"]=",join(encode.(values),";"))',
            "end",
            'println("__ROOT_COUNT__")',
            "println(root_count)",
            'println("__SOLVER_OK__")',
            "",
        ]
    )


def rebuild(artifacts_dir: Path):
    paths, observed = validate_inputs(artifacts_dir)
    shared, source_json, ordered_contexts = systems.build_contexts(
        paths["p224_destination_weil_bridge.json"],
        paths["p224_additive_source_fixtures.json"],
        paths["p224_interpolation_status.json"],
        paths["p224_interpolation_source_fixtures.json"],
        NAMES,
    )
    source_identity = validate_source_identity(
        shared, source_json, paths["p224_additive_source_fixtures.json"]
    )
    system = symmetric.SymmetricDivisorSystem(
        shared["target"], shared["labels"], shared["functions"], shared["r2"]
    )
    control_equations, control_values, control_divisor_sha256 = symmetric_control(
        system,
        shared["target"],
        paths["p224_additive_root_p.json"],
        paths["p224_basis_homomorphism.json"],
    )
    contexts = {}
    for name in NAMES:
        ordered_context = ordered_contexts[name]
        pivot, normalized, equations = system.equations(ordered_context["source_image"])
        if pivot != ordered_context["pivot"] or normalized != ordered_context["normalized_good_image"]:
            raise ValueError(f"ordered and symmetric normalizations disagree for {name}")
        contexts[name] = {
            **ordered_context,
            "equations": equations,
            "system_sha256": lift.canonical_digest(equations),
        }
    interpolation_systems = json.loads(
        paths["p224_interpolation_tian_systems.json"].read_text()
    )
    if (
        interpolation_systems.get("format")
        != "nist-p224-interpolation-tian-systems-v1"
        or interpolation_systems.get("source_fixtures_sha256")
        != observed["p224_interpolation_source_fixtures.json"]
    ):
        raise ValueError("unqualified interpolation-system metadata")
    retained_rows = {
        row["name"]: row for row in interpolation_systems.get("systems", [])
    }
    for name in NAMES:
        row = retained_rows.get(name, {})
        if (
            row.get("source_argument_sha256")
            != contexts[name]["fixture"]["source_argument_sha256"]
            or row.get("source_kummer") != bridge.encode(contexts[name]["source_kummer"])
        ):
            raise ValueError(f"retained coordinate-input metadata drift for {name}")
    return {
        "paths": paths,
        "input_sha256": observed,
        "shared": shared,
        "system": system,
        "control_equations": control_equations,
        "control_values": control_values,
        "control_divisor_sha256": control_divisor_sha256,
        "contexts": contexts,
        "source_identity": source_identity,
    }


def emit(artifacts_dir: Path, run_dir: Path, out: Path):
    state = rebuild(artifacts_dir)
    run_dir.mkdir(parents=True, exist_ok=True)
    model = ordered.PrimitiveModel(state["shared"]["target"].field)
    rows = []
    for name in NAMES:
        script_path = run_dir / f"{name.lower()}.symmetric.jl"
        basis_path = run_dir / f"{name.lower()}.fresh-symmetric-basis.txt"
        stdout_path = run_dir / f"{name.lower()}.symmetric.stdout.log"
        stderr_path = run_dir / f"{name.lower()}.symmetric.stderr.log"
        script = render_solver(
            state["contexts"][name]["equations"],
            state["control_equations"],
            state["control_values"],
            model,
            basis_path,
        )
        atomic_write(script_path, script)
        rows.append(
            {
                "name": name,
                "source_argument_sha256": state["contexts"][name]["fixture"][
                    "source_argument_sha256"
                ],
                "source_kummer": bridge.encode(state["contexts"][name]["source_kummer"]),
                "normalized_good_image": bridge.encode(
                    state["contexts"][name]["normalized_good_image"]
                ),
                "pivot": state["contexts"][name]["pivot"],
                "symmetric_system_sha256": state["contexts"][name]["system_sha256"],
                "equation_count": len(state["contexts"][name]["equations"]),
                "equation_term_counts": [
                    len(polynomial.terms)
                    for polynomial in state["contexts"][name]["equations"]
                ],
                "script": script_path.name,
                "script_sha256": sha256(script_path),
                "basis": basis_path.name,
                "stdout": stdout_path.name,
                "stderr": stderr_path.name,
            }
        )
    metadata = {
        "format": "nist-p224-source-only-symmetric-recovery-metadata-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "target": TARGET,
        "neighbor": NEIGHBOR,
        "anchor": "-pi(P)",
        "protocol_sha256": state["input_sha256"][
            "P224_SOURCE_ONLY_SYMMETRIC_RECOVERY_PROTOCOL.md"
        ],
        "input_sha256": state["input_sha256"],
        "source_identity": state["source_identity"],
        "control_divisor_sha256": state["control_divisor_sha256"],
        "control_system_sha256": lift.canonical_digest(state["control_equations"]),
        "coefficient_field": {
            "prime": hex(model.prime),
            "degree": 6,
            "primitive_element": "a=z+u",
            "primitive_minpoly_low_to_high": [hex(value) for value in model.minpoly],
        },
        "variables": list(symmetric.VARIABLES),
        "systems": rows,
        "forbidden_target_inputs": sorted(FORBIDDEN_TARGET_INPUTS),
        "retained_target_basis_or_roots_consumed": False,
        "scope": (
            "two fresh source-coordinate symmetric Tian systems; no solver outcome, "
            "target divisor candidate, signed global map, transpose, composition, "
            "retraction, complexity reduction, or speed claim"
        ),
    }
    atomic_json(out, metadata)
    return metadata


def validate_metadata(
    metadata_path: Path,
    artifacts_dir: Path,
    run_dir: Path,
    rebuild_state: bool = True,
):
    metadata = json.loads(metadata_path.read_text())
    if rebuild_state:
        state = rebuild(artifacts_dir)
        observed = state["input_sha256"]
    else:
        _paths, observed = validate_inputs(artifacts_dir)
        state = None
    if (
        metadata.get("format")
        != "nist-p224-source-only-symmetric-recovery-metadata-v1"
        or metadata.get("curve") != "P-224"
        or metadata.get("standing") != "producer-unverified"
        or metadata.get("target") != TARGET
        or metadata.get("neighbor") != NEIGHBOR
        or metadata.get("input_sha256") != observed
        or (
            state is not None
            and metadata.get("source_identity") != state["source_identity"]
        )
        or metadata.get("retained_target_basis_or_roots_consumed")
    ):
        raise ValueError("unqualified source-only recovery metadata")
    rows = metadata.get("systems", [])
    if [row.get("name") for row in rows] != list(NAMES):
        raise ValueError("source-only metadata has the wrong systems")
    for row in rows:
        name = row["name"]
        script_path = run_dir / row["script"]
        if (
            sha256(script_path) != row.get("script_sha256")
            or (
                state is not None
                and row.get("symmetric_system_sha256")
                != state["contexts"][name]["system_sha256"]
            )
            or (
                state is not None
                and row.get("source_kummer")
                != bridge.encode(state["contexts"][name]["source_kummer"])
            )
            or row.get("equation_count") != 11
        ):
            raise ValueError(f"source-only solver metadata drift for {name}")
    return metadata, rows, state


def run_solvers(
    metadata_path: Path,
    artifacts_dir: Path,
    run_dir: Path,
    julia: Path,
    project: Path,
    timeout: int,
):
    metadata, rows, _state = validate_metadata(
        metadata_path, artifacts_dir, run_dir, rebuild_state=False
    )
    version = subprocess.run(
        [str(julia), "--version"], capture_output=True, text=True, check=True
    ).stdout.strip()
    results = []
    for row in rows:
        command = [
            str(julia),
            "--startup-file=no",
            f"--project={project}",
            str(run_dir / row["script"]),
        ]
        started = time.perf_counter()
        try:
            process = subprocess.run(
                command,
                capture_output=True,
                text=True,
                timeout=timeout,
                check=False,
            )
            status = "completed" if process.returncode == 0 else "failed"
            returncode = process.returncode
            stdout = process.stdout
            stderr = process.stderr
        except subprocess.TimeoutExpired as error:
            status = "timeout"
            returncode = None
            stdout = error.stdout or ""
            stderr = error.stderr or ""
            if isinstance(stdout, bytes):
                stdout = stdout.decode(errors="replace")
            if isinstance(stderr, bytes):
                stderr = stderr.decode(errors="replace")
        elapsed = time.perf_counter() - started
        stdout_path = run_dir / row["stdout"]
        stderr_path = run_dir / row["stderr"]
        atomic_write(stdout_path, stdout)
        atomic_write(stderr_path, stderr)
        basis_path = run_dir / row["basis"]
        result = {
            "name": row["name"],
            "status": status,
            "returncode": returncode,
            "elapsed_wall_seconds": elapsed,
            "command": command,
            "stdout_sha256": sha256(stdout_path),
            "stderr_sha256": sha256(stderr_path),
            "basis_sha256": sha256(basis_path) if basis_path.is_file() else None,
        }
        results.append(result)
        if status != "completed":
            break
    receipt = {
        "format": "nist-p224-source-only-symmetric-recovery-execution-v1",
        "standing": "producer-unverified",
        "metadata_sha256": sha256(metadata_path),
        "julia_version_command": version,
        "platform": platform.platform(),
        "timeout_seconds_per_system": timeout,
        "results": results,
        "all_processes_completed": (
            len(results) == len(rows)
            and all(row["status"] == "completed" for row in results)
        ),
    }
    receipt_path = run_dir / "execution.json"
    atomic_json(receipt_path, receipt)
    if not receipt["all_processes_completed"]:
        raise RuntimeError(f"source-only symmetric solver did not complete: {receipt_path}")
    return receipt


def marker_value(lines, marker, cast=str):
    try:
        return cast(lines[lines.index(marker) + 1])
    except (ValueError, IndexError) as error:
        raise ValueError(f"solver transcript omits {marker}") from error


def parse_solver_output(path: Path):
    lines = path.read_text().splitlines()
    # One complete stdout stream in the exact order emitted by render_solver.
    # A second partial run must never supply missing markers for the first.
    layout = (
        "__JULIA_VERSION__", None, "__NEMO_VERSION__", None,
        "__GROEBNER_VERSION__", None, "__CONTROL_OK__", "__SYSTEM_BEGIN__", "11",
        "__GB_SECONDS__", None, "__GB_LENGTH__", None,
        "__QUOTIENT_DIMENSION__", None, "__CHARPOLY_DEGREE__", None,
        "__SEPARATING_SEED__", None, None, None, "__ROOT_COUNT__", None,
        "__SOLVER_OK__",
    )
    if len(lines) != len(layout) or any(
        expected is not None and actual != expected
        for actual, expected in zip(lines, layout)
    ):
        raise ValueError("incomplete symmetric solver transcript")
    for marker in ("__JULIA_VERSION__", "__NEMO_VERSION__", "__GROEBNER_VERSION__"):
        if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", marker_value(lines, marker)):
            raise ValueError("malformed solver version")
    elapsed = marker_value(lines, "__GB_SECONDS__", float)
    length = marker_value(lines, "__GB_LENGTH__", int)
    if not math.isfinite(elapsed) or elapsed < 0 or length <= 0:
        raise ValueError("invalid solver statistics")
    dimension = marker_value(lines, "__QUOTIENT_DIMENSION__", int)
    root_count = marker_value(lines, "__ROOT_COUNT__", int)
    if dimension != 2 or root_count != 2:
        raise ValueError("symmetric quotient is not two distinct roots")
    if (marker_value(lines, "__CHARPOLY_DEGREE__", int) != dimension
            or marker_value(lines, "__SEPARATING_SEED__", int) != 1):
        raise ValueError("inconsistent solver metadata")
    roots = []
    for line in lines:
        match = re.fullmatch(r"ROOT\[(\d+)\]=(.*)", line)
        if not match:
            continue
        if int(match.group(1)) != len(roots) + 1:
            raise ValueError("nonconsecutive symmetric root indices")
        values = [
            [int(coefficient) for coefficient in value.split(",")]
            for value in match.group(2).split(";")
        ]
        if len(values) != 7 or any(len(value) != 6 for value in values):
            raise ValueError("malformed coefficient-field symmetric root")
        roots.append(values)
    if len(roots) != 2 or roots[0] == roots[1]:
        raise ValueError("symmetric transcript requires two distinct roots")
    return {
        "julia_version": marker_value(lines, "__JULIA_VERSION__"),
        "nemo_version": marker_value(lines, "__NEMO_VERSION__"),
        "groebner_version": marker_value(lines, "__GROEBNER_VERSION__"),
        "gb_seconds": elapsed,
        "gb_length": length,
        "quotient_dimension": dimension,
        "charpoly_degree": marker_value(lines, "__CHARPOLY_DEGREE__", int),
        "separating_seed": marker_value(lines, "__SEPARATING_SEED__", int),
        "primitive_roots": roots,
    }


def divisor_from_symmetric_root(values, field):
    if len(values) != 7:
        raise ValueError("symmetric root must have seven coordinates")
    s1, s2, s3, v0, v1, v2, _tau = values
    return bridge.Divisor(
        (-s3, s2, -s1, field.one),
        (v0, v1, v2),
    )


def verify_root_pair(name, transcript, state, model, ring, residual, even):
    primitive = ordered.PrimitiveModel(state["shared"]["target"].field)
    context = state["contexts"][name]
    decoded_roots = [
        [primitive.decode(coefficient) for coefficient in root]
        for root in transcript["primitive_roots"]
    ]
    rows = []
    spaces = []
    for index, values in enumerate(decoded_roots, 1):
        lift.require_exact_root(context["equations"], values)
        divisor = divisor_from_symmetric_root(
            values, state["shared"]["target"].field
        )
        state["shared"]["target"].check(divisor, 3)
        good = [polynomial.evaluate(values) for polynomial in state["system"].h]
        if not bridge.projective_equal(good, context["source_image"]):
            raise ValueError(f"{name} symmetric root does not re-encode Tian values")
        kummer = even.coordinates(even.values(divisor))
        if not bridge.projective_equal(kummer, context["source_kummer"]):
            raise ValueError(f"{name} symmetric root does not re-encode source Kummer")
        h_value = state["system"].h[context["pivot"]].evaluate(values)
        disc = state["system"].discriminant.evaluate(values)
        v2 = values[5]
        if not h_value or not disc or not v2:
            raise ValueError(f"{name} symmetric root leaves the saturated chart")
        encoded_divisor = bridge.encode_divisor(divisor)
        space = km.divisor_space(ring, divisor, residual)
        if len(space) != 14:
            raise ValueError(f"{name} recovered divisor has the wrong KM rank")
        spaces.append(space)
        rows.append(
            {
                "root_index": index,
                "root_sha256": json_digest(bridge.encode(values)),
                "divisor_sha256": json_digest(encoded_divisor),
                "representative_divisor": encoded_divisor,
                "matrix_sha256": km.matrix_digest(space),
                "saturation_factors_nonzero": True,
                "all_eleven_equations_zero": True,
                "tian_image_reencoded": True,
                "source_kummer_reencoded": True,
            }
        )
    if model.equal(spaces[0], spaces[1]):
        raise ValueError(f"{name} symmetric roots represent the same class")
    if not model.equal(model.negate(spaces[0]), spaces[1]):
        raise ValueError(f"{name} symmetric roots are not inverse classes")
    return {
        "name": name,
        "solver": {key: value for key, value in transcript.items() if key != "primitive_roots"},
        "roots": rows,
        "distinct_inverse_non_2_torsion_pair": True,
    }, spaces


def load_anchor(state, artifacts_dir: Path, ring, residual):
    root = json.loads((artifacts_dir / "p224_additive_root_p.json").read_text())
    basis_artifact = json.loads((artifacts_dir / "p224_basis_homomorphism.json").read_text())
    p_row = next(
        row
        for row in basis_artifact["finite_homomorphism_certificate"]["fixtures"]
        if row["name"] == "P"
    )
    selected_digest = p_row["selected_divisor_sha256"]
    alternate_digest = p_row["alternate_divisor_sha256"]
    by_digest = {
        row["divisor_sha256"]: row for row in root.get("divisor_orbits", [])
    }
    if set(by_digest) != {selected_digest, alternate_digest}:
        raise ValueError("fixed P anchor pair disagrees with the basis artifact")
    result = {}
    for sign, digest in (("positive", selected_digest), ("negative", alternate_digest)):
        encoded = by_digest[digest]["representative_divisor"]
        if json_digest(encoded) != digest:
            raise ValueError(f"fixed {sign} P divisor digest mismatch")
        divisor = km.decode_divisor(encoded, state["shared"]["target"].field)
        state["shared"]["target"].check(divisor, 3)
        space = km.divisor_space(ring, divisor, residual)
        if len(space) != 14:
            raise ValueError(f"fixed {sign} P anchor has wrong rank")
        result[sign] = {
            "divisor_sha256": digest,
            "matrix_sha256": km.matrix_digest(space),
            "space": space,
        }
    return result


def class_matches(model, point, candidates):
    return [index for index, candidate in enumerate(candidates) if model.equal(point, candidate)]


def sign_decision(model, translated, neighbor_spaces):
    rows = []
    accepted = []
    for index, point in enumerate(translated):
        matches = class_matches(model, point, neighbor_spaces)
        rows.append(
            {
                "target_root_index": index + 1,
                "translated_matrix_sha256": km.matrix_digest(point),
                "neighbor_root_indices": [value + 1 for value in matches],
            }
        )
        if matches:
            accepted.append(index)
    return rows, accepted


def changed_root_rejected(state, values):
    mutated = list(values)
    mutated[0] += state["shared"]["target"].field.one
    try:
        lift.require_exact_root(state["contexts"][TARGET]["equations"], mutated)
    except ValueError:
        return True
    return False


def changed_source_rejected(state):
    row = state["contexts"][TARGET]["fixture"]
    mutated = json.loads(json.dumps(row["source_argument"]))
    encoded = mutated[0][0][0]["a"][0]
    mutated[0][0][0]["a"][0] = hex(int(encoded, 16) ^ 1)
    return json_digest(mutated) != row["source_argument_sha256"]


def post_selection_grade(artifacts_dir: Path, selected_digest: str):
    path = artifacts_dir / "p224_interpolation_destination_orientation.json"
    artifact = json.loads(path.read_text())
    if (
        artifact.get("format")
        != "nist-p224-interpolation-destination-orientation-v1"
        or artifact.get("curve") != "P-224"
        or artifact.get("standing") != "producer-unverified"
        or not all(artifact.get("checks", {}).values())
    ):
        raise ValueError("unqualified post-selection orientation grade")
    expected = artifact.get("orientation", {}).get(
        "selected_divisor_sha256", {}
    ).get(TARGET)
    return {
        "artifact": path.name,
        "artifact_sha256": sha256(path),
        "expected_selected_divisor_sha256": expected,
        "selected_digest_agrees": selected_digest == expected,
        # The operator saw this fixture's expected digest before the first run.
        # The call order in verify() cannot establish independent blinding.
        "operator_saw_expected_digest_before_selection": True,
        "blind_holdout": False,
    }


def check_basis_record(path, length):
    lines = path.read_text().splitlines()
    if length <= 0 or len(lines) != length or any(
        not line.startswith(f"G[{index}]=") or not line.partition("=")[2].strip()
        for index, line in enumerate(lines, 1)
    ):
        raise ValueError(f"inconsistent basis record for {path.name}")


def execution_records(execution, metadata_digest):
    rows = execution.get("results")
    if (
        execution.get("format") != "nist-p224-source-only-symmetric-recovery-execution-v1"
        or execution.get("standing") != "producer-unverified"
        or execution.get("metadata_sha256") != metadata_digest
        or execution.get("all_processes_completed") is not True
        or not isinstance(rows, list)
        or len(rows) != len(NAMES)
    ):
        raise ValueError("unqualified source-only execution receipt")
    for name, row in zip(NAMES, rows):
        if (
            not isinstance(row, dict)
            or row.get("name") != name
            or row.get("status") != "completed"
            or type(row.get("returncode")) is not int
            or row["returncode"] != 0
        ):
            raise ValueError(f"invalid execution record for {name}")
    return dict(zip(NAMES, rows))


def verify(
    metadata_path: Path,
    artifacts_dir: Path,
    run_dir: Path,
    out: Path,
):
    started = time.perf_counter()
    metadata, rows, state = validate_metadata(metadata_path, artifacts_dir, run_dir)
    execution_path = run_dir / "execution.json"
    execution = json.loads(execution_path.read_text())
    execution_rows = execution_records(execution, sha256(metadata_path))
    transcripts = {}
    solver_receipts = {}
    for row in rows:
        name = row["name"]
        stdout_path = run_dir / row["stdout"]
        stderr_path = run_dir / row["stderr"]
        basis_path = run_dir / row["basis"]
        receipt = execution_rows.get(name, {})
        if (
            receipt.get("stdout_sha256") != sha256(stdout_path)
            or receipt.get("stderr_sha256") != sha256(stderr_path)
            or receipt.get("basis_sha256") != sha256(basis_path)
            or stderr_path.read_text()
        ):
            raise ValueError(f"unqualified solver execution for {name}")
        transcripts[name] = parse_solver_output(stdout_path)
        check_basis_record(basis_path, transcripts[name]["gb_length"])
        solver_receipts[name] = {
            **receipt,
            "script_sha256": row["script_sha256"],
            "basis_sha256": sha256(basis_path),
        }

    bridge_json, _bridge_inputs, target, ring, residual, base_space = basis.build_context(
        state["paths"]["p224_destination_weil_bridge.json"]
    )
    del bridge_json, target
    model = km.KhuriMakdisiLarge(ring, base_space)
    theta = bridge.normalized_theta_constants(
        state["shared"]["engine"], state["shared"]["quotient"]
    )
    even = bridge.EvenKummer(state["shared"]["target"], theta)
    pair_rows = {}
    pair_spaces = {}
    for name in NAMES:
        pair_rows[name], pair_spaces[name] = verify_root_pair(
            name, transcripts[name], state, model, ring, residual, even
        )

    anchors = load_anchor(state, artifacts_dir, ring, residual)
    translated = [
        model.add(space, anchors["negative"]["space"])
        for space in pair_spaces[TARGET]
    ]
    decisions, accepted = sign_decision(model, translated, pair_spaces[NEIGHBOR])
    if len(accepted) != 1:
        raise ValueError(f"anchored source-only decision is not unique: {accepted}")
    selected_index = accepted[0]
    selected_digest = pair_rows[TARGET]["roots"][selected_index]["divisor_sha256"]
    grade = post_selection_grade(artifacts_dir, selected_digest)
    if not grade["selected_digest_agrees"]:
        raise ValueError("source-only selected target sign fails the post-selection grade")

    mutated_neighbor_rows, mutated_neighbor_accepted = sign_decision(
        model, translated, pair_spaces[TARGET]
    )
    positive_translated = [
        model.add(space, anchors["positive"]["space"])
        for space in pair_spaces[TARGET]
    ]
    positive_rows, positive_accepted = sign_decision(
        model, positive_translated, pair_spaces[NEIGHBOR]
    )
    forbidden_rejected = False
    try:
        reject_forbidden_input(
            artifacts_dir / "p224_interpolation_root_two_p_plus_r.json"
        )
    except ValueError:
        forbidden_rejected = True
    mutations = {
        "changed_target_source_limb": {
            "rejected": changed_source_rejected(state),
            "stage": "source digest before solving",
        },
        "neighbor_kummer_replaced_by_target": {
            "rejected": len(mutated_neighbor_accepted) != 1,
            "accepted_target_root_indices": [value + 1 for value in mutated_neighbor_accepted],
            "comparisons": mutated_neighbor_rows,
        },
        "anchor_flipped_to_positive_pi_P": {
            "rejected": len(positive_accepted) != 1
            or (
                pair_rows[TARGET]["roots"][positive_accepted[0]]["divisor_sha256"]
                != grade["expected_selected_divisor_sha256"]
            ),
            "accepted_target_root_indices": [value + 1 for value in positive_accepted],
            "comparisons": positive_rows,
        },
        "changed_symmetric_root_coefficient": {
            "rejected": changed_root_rejected(
                state,
                [
                    ordered.PrimitiveModel(state["shared"]["target"].field).decode(value)
                    for value in transcripts[TARGET]["primitive_roots"][0]
                ],
            ),
            "stage": "eleven-equation replay",
        },
        "retained_target_candidate_path": {
            "rejected": forbidden_rejected,
            "stage": "input policy",
        },
    }
    checks = {
        "all_frozen_input_hashes_bound": metadata["input_sha256"]
        == EXPECTED_INPUT_SHA256,
        "source_coordinate_identity_verified_without_scalars": (
            metadata["source_identity"]["coordinate_identity_verified"]
            and not metadata["source_identity"]["construction_scalars_read_by_evaluator"]
        ),
        "both_fresh_quotients_have_dimension_two": all(
            transcripts[name]["quotient_dimension"] == 2 for name in NAMES
        ),
        "four_distinct_coefficient_field_roots_replayed": all(
            len(pair_rows[name]["roots"]) == 2 for name in NAMES
        ),
        "both_pairs_are_distinct_inverse_non_2_torsion_classes": all(
            pair_rows[name]["distinct_inverse_non_2_torsion_pair"] for name in NAMES
        ),
        "unique_negative_P_anchored_sign_selected": len(accepted) == 1,
        "post_selection_grade_agrees": grade["selected_digest_agrees"],
        "all_five_mutations_rejected": all(
            row["rejected"] for row in mutations.values()
        ),
        "retained_target_basis_or_roots_not_consumed": not metadata[
            "retained_target_basis_or_roots_consumed"
        ],
    }
    result = {
        "format": "nist-p224-source-only-symmetric-recovery-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "scope": (
            "one unblinded source-coordinate symmetric Tian regression and anchored "
            "sign selection; no rational global formula, second generic fixture, "
            "remaining exceptional atlas, transpose, composition, retraction, "
            "P-256 completion, complexity reduction, or speed claim"
        ),
        "protocol_sha256": metadata["protocol_sha256"],
        "metadata_sha256": sha256(metadata_path),
        "execution_sha256": sha256(execution_path),
        "input_sha256": metadata["input_sha256"],
        "source_identity": metadata["source_identity"],
        "solver_receipts": solver_receipts,
        "recovered_pairs": pair_rows,
        "anchor": {
            sign: {key: value for key, value in row.items() if key != "space"}
            for sign, row in anchors.items()
        },
        "anchored_selection": {
            "anchor_sign": "negative",
            "anchor_divisor_sha256": anchors["negative"]["divisor_sha256"],
            "comparisons": decisions,
            "selected_target_root_index": selected_index + 1,
            "selected_target_divisor_sha256": selected_digest,
            "unique": True,
        },
        "post_selection_grade": grade,
        "mutation_controls": mutations,
        "checks": checks,
        "measured_wall_seconds": time.perf_counter() - started,
        "regression_checks_passed": all(checks.values()),
        "source_only_symmetric_recovery_verified": False,
        "global_source_map_verified": False,
        "global_exceptional_atlas_verified": False,
        "polarized_dual_composition_verified": False,
        "p256_signed_map_verified": False,
        "complexity_reduction_established": False,
    }
    atomic_json(out, result)
    if not all(checks.values()):
        failed = [name for name, value in checks.items() if not value]
        raise AssertionError(f"source-only symmetric recovery checks failed: {failed}")
    return result


def main():
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="command", required=True)
    for name in ("emit", "run", "verify"):
        subparser = subparsers.add_parser(name)
        subparser.add_argument(
            "--artifacts-dir", type=Path, default=ROOT / "artifacts"
        )
        subparser.add_argument(
            "--run-dir", type=Path, default=ROOT / "runs" / "source-only-symmetric-recovery"
        )
        if name != "emit":
            subparser.add_argument(
                "--metadata",
                type=Path,
                default=ROOT / "runs" / "source-only-symmetric-recovery" / "metadata.json",
            )
    emit_parser = subparsers.choices["emit"]
    emit_parser.add_argument(
        "--out",
        type=Path,
        default=ROOT / "runs" / "source-only-symmetric-recovery" / "metadata.json",
    )
    run_parser = subparsers.choices["run"]
    run_parser.add_argument("--julia", type=Path, required=True)
    run_parser.add_argument("--project", type=Path, required=True)
    run_parser.add_argument("--timeout", type=int, default=3600)
    verify_parser = subparsers.choices["verify"]
    verify_parser.add_argument(
        "--out", type=Path, default=ROOT / "artifacts" / "p224_source_only_symmetric_recovery.json"
    )
    args = parser.parse_args()
    if args.command == "emit":
        result = emit(args.artifacts_dir, args.run_dir, args.out)
        print(json.dumps({"systems": len(result["systems"]), "out": str(args.out)}, sort_keys=True))
    elif args.command == "run":
        result = run_solvers(
            args.metadata,
            args.artifacts_dir,
            args.run_dir,
            args.julia,
            args.project,
            args.timeout,
        )
        print(json.dumps(result, indent=2, sort_keys=True))
    else:
        result = verify(args.metadata, args.artifacts_dir, args.run_dir, args.out)
        print(
            json.dumps(
                {
                    "out": str(args.out),
                    "selected_target_divisor_sha256": result["anchored_selection"][
                        "selected_target_divisor_sha256"
                    ],
                    "source_only_symmetric_recovery_verified": result[
                        "source_only_symmetric_recovery_verified"
                    ],
                },
                indent=2,
                sort_keys=True,
            )
        )


if __name__ == "__main__":
    main()
