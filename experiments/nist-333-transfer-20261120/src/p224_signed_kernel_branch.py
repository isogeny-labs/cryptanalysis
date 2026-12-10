#!/usr/bin/env python3
"""Execute the exact signed zero branch on the selected P-224 kernel."""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import json
import sys
import time
from pathlib import Path


ROOT = Path(__file__).parents[1]
PROTOCOL = ROOT / "P224_SIGNED_KERNEL_BRANCH_PROTOCOL_V3.md"
EXPECTED_PROTOCOL_SHA256 = (
    "0241bbfe7ed360d3823b9ebb013089e37ee3cba5876b5ea1439d1ceb2a93d935"
)
ADMITTED_V2_PRODUCER_SHA256 = (
    "fcd7cf8738101ad3d267b054c4f7316538066c20ab90dc07a0f5a04c600f6a00"
)
ADMITTED_V2_PROTOCOL_SHA256 = (
    "d25a3534e43ddd6d1cf43b98a0ed5454e91878e0bd5324ece65c35a2b60f2856"
)
ADMITTED_V2_STATE_SHA256 = (
    "11b74c03dc6d66ebda48f17db4f2ab98d7c10e04c288fd7a5f5978425b794173"
)
BOUND_INPUTS = {
    "src/finite_field_theta.py": (
        "bf5566e3ccce6ea7667f0e2ea3f95021f49f096ed1b387bb2800fc5a5bf60df4"
    ),
    "artifacts/evidence.json": (
        "09e9574645c8a3598309ad0abdab747e112d2bd694861f6fac13931cd2c1e9e7"
    ),
    "artifacts/p224_destination_weil_bridge.json": (
        "84e735cbe747a38d2948f810051eb6faaa921412f84bc07ea3f294376d768c84"
    ),
    "artifacts/p224_point_map_status.json": (
        "0079bd48265b99fb5ae5a0f8a1a7994eac2ec7cd3c31eaf9c57e77ee0d5ae3a1"
    ),
    "artifacts/p224_jacobian_km.json": (
        "7ae8c8ce25af2fd15031b96b4cc091fb9efa41d3131eace2a34501092a154928"
    ),
    "artifacts/p224_additive_root_p.json": (
        "9f428e22deb85b793f998a1429451070496749a494cb1bb18cdb1056c3e0279e"
    ),
    "artifacts/p224_signed_orientation.json": (
        "d65b5be555ccd27f79015e1a6e1292bb14c9659a26d56d5c9dfce228c32456c6"
    ),
    "artifacts/p224_rational_translated_atlas.json": (
        "3f948b5cd80c13f6054c576c5f1240c66c0854e1a165a3bd8e43156562f383ce"
    ),
}


def load_module(name: str, relative: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


ft = load_module("p224_signed_kernel_finite_field_theta", "src/finite_field_theta.py")
km = load_module("p224_signed_kernel_jacobian_km", "src/p224_jacobian_km.py")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def json_digest(value) -> str:
    return hashlib.sha256(
        json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
    ).hexdigest()


def encode_source_point(point):
    if point is None:
        return None
    return {"x": point[0].as_json(), "y": point[1].as_json()}


def encode_source_product(product):
    return [encode_source_point(point) for point in product]


def source_key(product) -> str:
    return json.dumps(
        encode_source_product(product), sort_keys=True, separators=(",", ":")
    )


def image_digest(image) -> str:
    return json_digest([coordinate.as_json() for coordinate in image])


def validate_bound_hashes(expected, observed):
    if set(expected) != set(observed):
        raise ValueError("bound input set changed")
    for name, digest in expected.items():
        if observed[name] != digest:
            raise ValueError(f"bound input digest changed: {name}")


def bound_input_hashes():
    if sha256(PROTOCOL) != EXPECTED_PROTOCOL_SHA256:
        raise ValueError("signed-kernel protocol digest changed")
    observed = {name: sha256(ROOT / name) for name in BOUND_INPUTS}
    validate_bound_hashes(BOUND_INPUTS, observed)
    return observed


def p224_kernel_record(evidence):
    curves = evidence.get("curves", [])
    if not isinstance(curves, dict) or "P-224" not in curves:
        raise ValueError("expected keyed P-224 evidence row")
    kernel = curves["P-224"].get(
        "zero_scalar_diagonal_incidence_alternate_kernel", {}
    )
    expected_matrix = [
        [1, 0, 0, 0, 0, 1],
        [0, 1, 0, 1, 1, 0],
        [0, 0, 1, 1, 0, 1],
    ]
    if not (
        kernel.get("cardinality") == 27
        and kernel.get("maximal_isotropic")
        and kernel.get("frobenius_stable")
        and kernel.get("factor_transverse")
        and kernel.get("scalar_diagonal_incidence") == []
        and kernel.get("generator_matrix_mod_3") == expected_matrix
        and len(kernel.get("generators", [])) == 3
    ):
        raise ValueError("unqualified selected P-224 kernel evidence")
    return kernel


def decode_base_value(encoded, base):
    return base.e(
        [int(value, 16) for value in encoded["a"]],
        [int(value, 16) for value in encoded["b"]],
    )


def decode_evidence_product(encoded, field):
    base = field.base
    product = []
    for point in encoded:
        if point is None:
            product.append(None)
            continue
        x = field.e([decode_base_value(point["x"], base)])
        y = field.e([decode_base_value(point["y"], base)])
        product.append((x, y))
    return tuple(product)


def build_reverse_table(kernel):
    table = {}
    for coefficients, product in sorted(kernel.items()):
        key = source_key(product)
        if key in table:
            raise ValueError("selected-kernel source encoding collided")
        table[key] = tuple(coefficients)
    require_complete_table(table)
    return table


def require_complete_table(table):
    expected = set(itertools.product(range(3), repeat=3))
    if len(table) != 27 or set(table.values()) != expected:
        raise ValueError("signed-kernel lookup table is incomplete")


def signed_kernel_lookup(product, table, zero):
    coefficients = table.get(source_key(product))
    if coefficients is None:
        raise ValueError("source point is outside the selected kernel branch")
    return coefficients, zero


def cache_path(cache_root: Path, label: str, state_digest: str):
    return cache_root / f"{label}-{state_digest[:16]}.json"


def cached_receipt(cache_root, label, state_digest, action, admitted_states=()):
    for admitted_state in (state_digest, *admitted_states):
        path = cache_path(cache_root, label, admitted_state)
        if not path.exists():
            continue
        payload = json.loads(path.read_text())
        if (
            payload.get("format") == "nist-p224-signed-kernel-cache-v1"
            and payload.get("state_sha256") == admitted_state
            and payload.get("label") == label
        ):
            payload["cache_hit"] = True
            payload["admitted_prior_state"] = admitted_state != state_digest
            return payload
    path = cache_path(cache_root, label, state_digest)
    started = time.perf_counter()
    payload = action()
    payload.update(
        {
            "format": "nist-p224-signed-kernel-cache-v1",
            "state_sha256": state_digest,
            "label": label,
            "elapsed_seconds": time.perf_counter() - started,
            "cache_hit": False,
            "admitted_prior_state": False,
        }
    )
    cache_root.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n")
    return payload


def zero_laws_pass(receipt):
    return bool(
        receipt.get("zero_plus_zero_equal")
        and receipt.get("negative_zero_equal")
    )


def load_inputs(observed_hashes):
    payloads = {
        name: json.loads((ROOT / name).read_text())
        for name in BOUND_INPUTS
        if name.endswith(".json")
    }
    if payloads["artifacts/evidence.json"].get("format") != "nist-333-evidence-v1":
        raise ValueError("unexpected NIST evidence format")
    if (
        payloads["artifacts/p224_destination_weil_bridge.json"].get("format")
        != "nist-p224-destination-weil-bridge-v1"
        or payloads["artifacts/p224_point_map_status.json"].get("format")
        != "nist-p224-point-map-status-v1"
        or payloads["artifacts/p224_jacobian_km.json"].get("format")
        != "nist-p224-jacobian-khuri-makdisi-v1"
        or payloads["artifacts/p224_additive_root_p.json"].get("format")
        != "nist-p224-additive-tian-roots-v1"
        or payloads["artifacts/p224_signed_orientation.json"].get("format")
        != "nist-p224-tian-signed-orientation-v1"
        or payloads["artifacts/p224_rational_translated_atlas.json"].get("format")
        != "nist-p224-rational-translated-atlas-v1"
    ):
        raise ValueError("unexpected signed-kernel dependency format")
    if not (
        payloads["artifacts/p224_point_map_status.json"]["kernel_fiber_checks"]
        ["three_generators_exactly_collapsed"]
        and payloads["artifacts/p224_jacobian_km.json"]["group_law_checks"]
        ["zero_self_equal"]
        and payloads["artifacts/p224_signed_orientation.json"]
        ["signed_orientation_verified"]
        and payloads["artifacts/p224_rational_translated_atlas.json"]
        ["rational_translated_class_atlas_verified"]
    ):
        raise ValueError("a bound signed-kernel dependency is not verified")
    payloads["observed_hashes"] = observed_hashes
    return payloads


def destination_context(payloads):
    bridge_json = payloads["artifacts/p224_destination_weil_bridge.json"]
    _, target, _, _, _, _ = km.bridge.load_p224()
    origin = km.decode_divisor(bridge_json["canonical_origin_divisor"], target.field)
    target.check(origin, 3)
    ring = km.PlaneQuarticRing(target.field, target.quartic)
    conic, residual = km.origin_conic_and_residual(target, origin)
    base_space = km.conic_base_space(ring, conic)
    origin_space = km.divisor_space(ring, origin, residual)
    model = km.KhuriMakdisiLarge(ring, base_space)

    orientation = payloads["artifacts/p224_signed_orientation.json"]
    root_p = payloads["artifacts/p224_additive_root_p.json"]
    selected_digest = orientation["selected_divisor_sha256"]
    selected_rows = [
        row for row in root_p["divisor_orbits"]
        if row.get("divisor_sha256") == selected_digest
    ]
    if len(selected_rows) != 1:
        raise ValueError("selected P divisor is not unique")
    selected_p = km.decode_divisor(
        selected_rows[0]["representative_divisor"], target.field
    )
    target.check(selected_p, 3)
    selected_p_space = km.divisor_space(ring, selected_p, residual)
    if len(selected_p_space) != 14:
        raise ValueError("selected P divisor space is not rank 14")
    return {
        "target": target,
        "ring": ring,
        "origin": origin,
        "residual": residual,
        "base_space": base_space,
        "origin_space": origin_space,
        "model": model,
        "selected_p_space": selected_p_space,
        "selected_p_digest": selected_digest,
    }


def build_certificate(cache_root: Path, progress=None):
    report = progress or (lambda _message: None)
    total_started = time.perf_counter()
    observed_hashes = bound_input_hashes()
    payloads = load_inputs(observed_hashes)
    source_sha = sha256(Path(__file__))
    state_digest = json_digest(
        {
            "protocol_sha256": EXPECTED_PROTOCOL_SHA256,
            "producer_sha256": source_sha,
            "input_sha256": observed_hashes,
        }
    )
    reconstructed_v2_state = json_digest(
        {
            "protocol_sha256": ADMITTED_V2_PROTOCOL_SHA256,
            "producer_sha256": ADMITTED_V2_PRODUCER_SHA256,
            "input_sha256": observed_hashes,
        }
    )
    if reconstructed_v2_state != ADMITTED_V2_STATE_SHA256:
        raise ValueError("admitted V2 receipt state does not reconstruct")

    mutation_expected = dict(BOUND_INPUTS)
    mutation_expected["artifacts/evidence.json"] = "0" * 64
    try:
        validate_bound_hashes(mutation_expected, observed_hashes)
        input_mutation_rejected = False
    except ValueError:
        input_mutation_rejected = True

    source_started = time.perf_counter()
    engine = ft.P224ThetaEngine()
    quotient = engine.quotient_theta_data()
    evidence_kernel = p224_kernel_record(payloads["artifacts/evidence.json"])
    decoded_generators = tuple(
        decode_evidence_product(row, engine.field)
        for row in evidence_kernel["generators"]
    )
    generators_equal = decoded_generators == tuple(engine.kernel_generators)
    if not generators_equal:
        raise AssertionError("engine generators differ from the retained evidence")
    coefficient_set = set(engine.kernel)
    source_point_set = set(engine.kernel.values())
    coefficients_complete = coefficient_set == set(
        itertools.product(range(3), repeat=3)
    )
    points_distinct = len(source_point_set) == 27
    killed_by_three = all(
        ft.nist.ec_mul(3, point, engine.a[index]) is None
        for product in engine.kernel.values()
        for index, point in enumerate(product)
    )
    if not (coefficients_complete and points_distinct and killed_by_three):
        raise AssertionError("engine selected-kernel enumeration failed")
    table = build_reverse_table(engine.kernel)
    source_setup_seconds = time.perf_counter() - source_started
    report(f"source kernel and quotient initialized in {source_setup_seconds:.6f}s")

    base_image = engine.quotient_kummer_image(engine.generic, quotient)
    base_image_sha256 = image_digest(base_image)
    rows = []
    for coefficients in sorted(engine.kernel):
        product = engine.kernel[coefficients]
        digest = json_digest(encode_source_product(product))

        def execute_row(coefficients=coefficients, product=product, digest=digest):
            translated = ft.add_product(engine.generic, product, engine.a)
            image = engine.quotient_kummer_image(translated, quotient)
            return {
                "coefficients": list(coefficients),
                "source_product_sha256": digest,
                "image_sha256": image_digest(image),
                "exact_base_image_equal": image == base_image,
            }

        label = "kernel-" + "-".join(map(str, coefficients))
        receipt = cached_receipt(
            cache_root,
            label,
            state_digest,
            execute_row,
            admitted_states=(ADMITTED_V2_STATE_SHA256,),
        )
        if (
            receipt["coefficients"] != list(coefficients)
            or receipt["source_product_sha256"] != digest
            or receipt["image_sha256"] != base_image_sha256
            or not receipt["exact_base_image_equal"]
        ):
            raise AssertionError(f"selected-kernel quotient fiber failed at {coefficients}")
        rows.append(receipt)
        report(f"kernel row {coefficients} ready")

    destination_started = time.perf_counter()
    destination = destination_context(payloads)
    model = destination["model"]
    zero = model.zero
    origin_space_equal = zero == destination["origin_space"]
    if len(zero) != 14 or not origin_space_equal:
        raise AssertionError("destination zero differs from the canonical origin space")
    lookup_rows = []
    for coefficients in sorted(engine.kernel):
        recovered, output = signed_kernel_lookup(engine.kernel[coefficients], table, zero)
        lookup_rows.append(
            {
                "coefficients": list(coefficients),
                "recovered_coefficients": list(recovered),
                "output_matrix_sha256": km.matrix_digest(output),
                "output_is_exact_zero_matrix": output == zero,
            }
        )
    destination_zero_sha256 = km.matrix_digest(zero)

    def zero_laws_action():
        doubled_zero = model.add(zero, zero)
        negative_zero = model.negate(zero)
        return {
            "zero_plus_zero_equal": model.equal(doubled_zero, zero),
            "negative_zero_equal": model.equal(negative_zero, zero),
            "zero_plus_zero_sha256": km.matrix_digest(doubled_zero),
            "negative_zero_sha256": km.matrix_digest(negative_zero),
        }

    zero_laws = cached_receipt(
        cache_root,
        "zero-laws",
        state_digest,
        zero_laws_action,
        admitted_states=(ADMITTED_V2_STATE_SHA256,),
    )
    if not zero_laws_pass(zero_laws):
        raise AssertionError("destination zero group laws failed")
    selected_p_is_zero = model.equal(destination["selected_p_space"], zero)
    if selected_p_is_zero:
        raise AssertionError("selected nonzero pi(P) equals the destination zero")
    destination_seconds = time.perf_counter() - destination_started
    report(f"destination signed-zero checks ready in {destination_seconds:.6f}s")

    transverse = (engine.data["three_basis"][0], None, None)
    transverse_in_table = source_key(transverse) in table
    try:
        signed_kernel_lookup(transverse, table, zero)
        transverse_branch_rejected = False
    except ValueError:
        transverse_branch_rejected = True

    def transverse_action():
        translated = ft.add_product(engine.generic, transverse, engine.a)
        image = engine.quotient_kummer_image(translated, quotient)
        return {
            "source_product_sha256": json_digest(encode_source_product(transverse)),
            "image_sha256": image_digest(image),
            "image_differs_from_selected_kernel_fiber": image != base_image,
        }

    transverse_receipt = cached_receipt(
        cache_root, "transverse-control", state_digest, transverse_action
    )
    mutated_table = dict(table)
    removed_product = engine.kernel[(2, 2, 2)]
    del mutated_table[source_key(removed_product)]
    try:
        require_complete_table(mutated_table)
        missing_entry_rejected = False
    except ValueError:
        missing_entry_rejected = True

    checks = {
        "bound_input_hashes_exact": True,
        "retained_kernel_certificate_qualified": True,
        "engine_generators_equal_retained_generators": generators_equal,
        "all_27_coefficient_triples_present": coefficients_complete,
        "all_27_source_products_distinct": points_distinct,
        "all_27_source_products_killed_by_three": killed_by_three,
        "all_27_direct_quotient_images_equal_base": len(rows) == 27
        and all(row["exact_base_image_equal"] for row in rows),
        "destination_zero_rank_14": len(zero) == 14,
        "destination_zero_equals_canonical_origin_space": origin_space_equal,
        "all_27_signed_lookups_return_exact_zero": len(lookup_rows) == 27
        and all(row["output_is_exact_zero_matrix"] for row in lookup_rows),
        "destination_zero_group_laws": zero_laws_pass(zero_laws),
        "selected_nonzero_pi_P_distinguished_from_zero": not selected_p_is_zero,
        "transverse_point_absent_from_kernel_table": not transverse_in_table,
        "transverse_branch_rejected": transverse_branch_rejected,
        "transverse_quotient_image_distinguished": transverse_receipt[
            "image_differs_from_selected_kernel_fiber"
        ],
        "missing_entry_mutation_rejected": missing_entry_rejected,
        "wrong_nonzero_output_mutation_rejected": not selected_p_is_zero,
        "bound_input_digest_mutation_rejected": input_mutation_rejected,
    }
    passed = all(checks.values())
    result = {
        "format": "nist-p224-signed-kernel-branch-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "passed": passed,
        "protocol_sha256": EXPECTED_PROTOCOL_SHA256,
        "producer_sha256": source_sha,
        "state_sha256": state_digest,
        "admitted_v2_producer_sha256": ADMITTED_V2_PRODUCER_SHA256,
        "admitted_v2_state_sha256": ADMITTED_V2_STATE_SHA256,
        "input_sha256": observed_hashes,
        "source_kernel": {
            "coefficient_field": "F_3^3",
            "cardinality": len(engine.kernel),
            "generator_matrix_mod_3": evidence_kernel["generator_matrix_mod_3"],
            "generic_guard_image_sha256": base_image_sha256,
            "direct_fiber_rows": rows,
        },
        "signed_destination_branch": {
            "domain": "the exact selected 27-element source kernel only",
            "codomain": "P-224 quartic Khuri--Makdisi large model",
            "operation": "strict exact-source lookup followed by return of backend zero",
            "destination_zero_matrix_sha256": destination_zero_sha256,
            "canonical_origin_divisor_sha256": json_digest(
                payloads["artifacts/p224_destination_weil_bridge.json"]
                ["canonical_origin_divisor"]
            ),
            "lookup_rows": lookup_rows,
            "zero_group_laws": zero_laws,
        },
        "negative_controls": {
            "transverse_three_torsion": transverse_receipt,
            "transverse_branch_rejected": transverse_branch_rejected,
            "missing_222_entry_rejected": missing_entry_rejected,
            "wrong_output_selected_pi_P_sha256": km.matrix_digest(
                destination["selected_p_space"]
            ),
            "wrong_output_rejected": not selected_p_is_zero,
            "bound_input_digest_mutation_rejected": input_mutation_rejected,
        },
        "checks": checks,
        "timing": {
            "source_setup_seconds": source_setup_seconds,
            "destination_seconds": destination_seconds,
            "measured_wall_seconds": time.perf_counter() - total_started,
            "kernel_row_cache_hits": sum(row["cache_hit"] for row in rows),
            "kernel_row_cache_misses": sum(not row["cache_hit"] for row in rows),
            "kernel_rows_admitted_from_v2": sum(
                row.get("admitted_prior_state", False) for row in rows
            ),
            "zero_laws_cache_hit": zero_laws["cache_hit"],
            "zero_laws_admitted_from_v2": zero_laws.get(
                "admitted_prior_state", False
            ),
            "transverse_control_cache_hit": transverse_receipt["cache_hit"],
        },
        "selected_kernel_in_signed_backend_verified": passed,
        "source_only_generic_signed_map_verified": False,
        "global_exceptional_atlas_verified": False,
        "polarized_dual_composition_verified": False,
        "complexity_reduction_established": False,
        "scope": (
            "exact selected-kernel exceptional branch to the signed Khuri--Makdisi "
            "zero, with all 27 direct quotient-fiber evaluations; no generic Tian "
            "recovery/sign selection, other exceptional charts, global homomorphism, "
            "transpose, multiplier-three composition, or DLP reduction"
        ),
    }
    return result


def failure_artifact(exc):
    return {
        "format": "nist-p224-signed-kernel-branch-v1",
        "curve": "P-224",
        "standing": "producer-unverified",
        "passed": False,
        "protocol_sha256": sha256(PROTOCOL) if PROTOCOL.exists() else None,
        "producer_sha256": sha256(Path(__file__)),
        "error_type": type(exc).__name__,
        "error": str(exc),
        "selected_kernel_in_signed_backend_verified": False,
        "source_only_generic_signed_map_verified": False,
        "polarized_dual_composition_verified": False,
        "complexity_reduction_established": False,
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--cache-root",
        type=Path,
        default=ROOT / "runs" / "signed-kernel-branch",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=ROOT / "artifacts" / "p224_signed_kernel_branch.json",
    )
    args = parser.parse_args()

    def progress(message):
        print(message, file=sys.stderr, flush=True)

    try:
        result = build_certificate(args.cache_root, progress=progress)
    except Exception as exc:
        result = failure_artifact(exc)
        args.out.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
        raise
    args.out.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    if not result["passed"]:
        raise SystemExit(1)
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
