import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

spec = importlib.util.spec_from_file_location('corpus', Path(__file__).with_name('current-corpus-gate.py'))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class RegisteredMathlibControls(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.manifest = Path('tools/lean/registered-mathlib-sources-20261117.json')
        self.record = json.loads((gate.ROOT / self.manifest).read_text())
        paths = {self.manifest}
        for path, row in self.record['sources'].items():
            paths.add(Path(path))
            paths.update(map(Path, row['project_inputs']))
        for path in paths:
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes((gate.ROOT / path).read_bytes())
        patch = mock.patch.object(gate, 'ROOT', self.root)
        patch.start()
        self.addCleanup(patch.stop)

    def write_manifest(self):
        (self.root / self.manifest).write_text(json.dumps(self.record))

    def test_original_sources_projects_and_queries_are_bound(self):
        rows = gate.registered_mathlib_sources()
        self.assertEqual(len(rows), 49)
        self.assertEqual(rows['suite/research/s4_border_20261213/OrderedBorder.lean']['native_names'], ['OrderedBorder.shiftPrefix', 'OrderedBorder.factor', 'OrderedBorder.signed'])
        self.assertEqual(rows['suite/research/s4_reduce_20261213/FilteredReduction.lean']['native_names'], ['FilteredReduction.coalesce', 'FilteredReduction.extendForm', 'FilteredReduction.quotient'])
        self.assertEqual(rows['suite/research/s4_pair_20261213/PairLift.lean']['native_names'], ['PairLift.heads', 'PairLift.trim', 'PairLift.rank', 'PairLift.minima'])
        self.assertEqual(rows['suite/research/s4_blocks_20261213/MonomialBlocks.lean']['native_names'], ['MonomialBlocks.collapse', 'MonomialBlocks.shift', 'MonomialBlocks.rank'])
        self.assertEqual(rows['suite/research/s4_affine_20261213/AffineSpan.lean']['native_names'], ['AffineSpan.once', 'AffineSpan.low', 'AffineSpan.stable', 'AffineSpan.obstruction'])
        self.assertEqual(rows['suite/research/s4_qbudget_20261213/Qbudget.lean']['native_names'], ['Qbudget.frontier', 'Qbudget.linear', 'Qbudget.monotone', 'Qbudget.equations'])
        qmin = rows['suite/research/s4_qmin_20261213/Qmin.lean']
        self.assertEqual(qmin['native_names'], ['Qmin.capacity', 'Qmin.restriction', 'Qmin.forced'])
        nine = rows['suite/research/s4_nine_20261213/Nine.lean']
        self.assertEqual(nine['native_names'], ['Nine.lower', 'Nine.margin'])
        macaulay = rows['suite/research/s4_macaulay_20261213/Macaulay.lean']
        self.assertEqual(macaulay['native_names'], [
            'Macaulay.complement', 'Macaulay.deficiency', 'Macaulay.layers',
        ])
        frontier = rows['suite/research/s4_frontier_20261213/Frontier.lean']
        self.assertEqual(frontier['native_names'], ['Frontier.depth', 'Frontier.size'])
        cascade = rows['suite/research/s4_cascade_20261213/Cascade.lean']
        self.assertEqual(cascade['native_names'], ['Cascade.upper', 'Cascade.minimum'])
        nested = rows['suite/research/s4_nested_20261213/Nested.lean']
        self.assertEqual(nested['native_names'], ['Nested.independent', 'Nested.lower'])
        selector = rows['suite/research/s4_selector_20261213/Selector.lean']
        self.assertEqual(selector['native_names'], [
            'Selector.upper', 'Selector.minimum', 'Selector.gap',
        ])
        fourth = rows['suite/research/s4_fourth_20261213/FourthGraph.lean']
        self.assertEqual(fourth['native_names'], [
            'FourthGraph.floorBound', 'FourthGraph.obstruction', 'FourthGraph.fiber',
        ])
        triple = rows['suite/research/s4_triple_20261213/TripleGraph.lean']
        self.assertEqual(triple['native_names'], [
            'TripleGraph.regular', 'TripleGraph.exceptional',
        ])
        double = rows['suite/research/s4_double_20261213/DoubleGraph.lean']
        self.assertEqual(double['native_names'], [
            'DoubleGraph.triangular', 'DoubleGraph.bound',
        ])
        adaptive = rows['suite/research/s4_adaptive_20261213/Adaptive.lean']
        self.assertEqual(adaptive['native_names'], [
            'Adaptive.prune', 'Adaptive.replaceRow', 'Adaptive.stop',
        ])
        symbolic = rows['suite/research/s4_symbolic_20261213/Symbolic.lean']
        self.assertEqual(symbolic['native_names'], [
            'Symbolic.image', 'Symbolic.exactKernel', 'Symbolic.stable',
        ])
        universal = rows['suite/research/s4_universal_20261213/Universal.lean']
        self.assertEqual(universal['native_names'], [
            'Universal.threshold', 'Universal.inverse', 'Universal.classes',
        ])
        menu = rows['suite/research/s4_menu_20261213/Menu.lean']
        self.assertEqual(menu['native_names'], ['Menu.independent', 'Menu.defect'])
        graph = rows['suite/research/s4_graph_20261213/Graph.lean']
        self.assertEqual(graph['native_names'], [
            'QuadGraph.weight', 'QuadGraph.cutoff', 'QuadGraph.fibers',
        ])
        floor = rows['suite/research/s4_floor_20261213/Floor.lean']
        self.assertEqual(floor['native_names'], ['GridFloor.image', 'GridFloor.saturation'])
        eight = rows['suite/research/s4_eight_20261213/Eight.lean']
        self.assertEqual(eight['native_names'], [
            'Eight.sumBound', 'Eight.four', 'Eight.scarcity',
        ])
        lift = rows['suite/research/s4_lift_20261213/Lift.lean']
        self.assertEqual(lift['native_names'], ['Lift.suffix', 'Lift.combine'])
        support = rows['suite/research/s4_support_20261213/Support.lean']
        self.assertEqual(support['native_names'], [
            'Support.omissionBound', 'Support.tight', 'Support.forced',
        ])
        prefix = rows['suite/research/s4_prefix_20261213/Prefix.lean']
        self.assertEqual(prefix['native_names'], ['Prefix.first', 'Prefix.compact'])
        extension = rows['suite/research/s4_extension_20261213/Extension.lean']
        self.assertEqual(extension['native_names'], ['Extension.capacity', 'Extension.packing'])
        direction = rows['suite/research/s4_direction_20261213/Direction.lean']
        self.assertEqual(direction['native_names'], ['Direction.factor', 'Direction.converse'])
        collision = rows['suite/research/s4_collision_20261213/Collision.lean']
        self.assertEqual(collision['native_names'], ['Collision.separate', 'Collision.noLower'])
        round_proof = rows['suite/research/s4_one_round_20261213/Round.lean']
        self.assertEqual(round_proof['native_names'], ['Round.image', 'Round.below'])
        span = rows['suite/research/s4_row_span_20261213/Filtered.lean']
        self.assertEqual(span['native_names'], [
            'Filtered.above', 'Filtered.leading', 'Filtered.bounded',
        ])
        buckets = rows['suite/research/s4_buckets_20261213/Buckets.lean']
        self.assertEqual(buckets['native_names'], [
            'Buckets.exchange', 'Buckets.diagonal', 'Buckets.factor',
            'Buckets.correction', 'Buckets.recover',
        ])
        labels = rows['suite/research/s4_labels_20261213/Labels.lean']
        self.assertEqual(labels['native_names'], ['GridLabels.pick', 'GridLabels.selectRows'])
        lower = rows['suite/research/s4_lower_20261213/Lower.lean']
        self.assertEqual(lower['native_names'], [
            'GridLower.specialize', 'GridLower.expand', 'GridLower.discriminant',
            'GridLower.completeSquare', 'GridLower.size',
        ])
        tower = rows['suite/research/s4_tower_20261213/Tower.lean']
        self.assertEqual(tower['native_names'], [
            'Tower.digits', 'Tower.tail', 'Tower.capped', 'Tower.cover',
        ])
        radix = rows['suite/research/s4_radix_20261213/Radix.lean']
        self.assertEqual(radix['native_names'], ['Radix.compress', 'Radix.cover'])
        ratchet = rows['research/prime_field_m3_pencil_ratchet_20261213/lean/PrimeM3PencilRatchet.lean']
        self.assertEqual(ratchet['role'], 'mathlib-proof')
        self.assertEqual(len(ratchet['native_names']), 14)
        self.assertEqual(ratchet['native_names'][0], 'PrimeM3PencilRatchet.mixed_sign_e2_nonzero')
        self.assertEqual(ratchet['native_names'][-1], 'PrimeM3PencilRatchet.nodal_quotient_evaluates_norm')
        prym = rows['research/prime_field_qq_prym_relations_20261212/lean/PrimeQqPrymRelations.lean']
        self.assertEqual(prym['role'], 'mathlib-proof')
        self.assertEqual(len(prym['native_names']), 21)
        self.assertEqual(prym['native_names'][0], 'PrimeQqPrymRelations.quadratic_quotient_roots')
        self.assertEqual(prym['native_names'][-1], 'PrimeQqPrymRelations.prym_gluing_parasitic_constraint_iff')
        gap = rows['suite/research/s4_grid_gap_20261212/GridGap.lean']
        self.assertEqual(gap['role'], 'mathlib-proof')
        self.assertEqual(gap['native_names'], [
            'GridGap.fibers', 'GridGap.orbits', 'GridGap.singular', 'GridGap.gap',
        ])
        blocks = rows['suite/research/s4_grid_blocks_20261212/GridBlocks.lean']
        self.assertEqual(blocks['role'], 'mathlib-proof')
        self.assertEqual(blocks['native_names'], [
            'GridBlocks.schur', 'GridBlocks.reuse', 'GridBlocks.backward',
        ])
        boundary = rows['suite/research/s4_grid_boundary_20261212/GridBoundary.lean']
        self.assertEqual(boundary['role'], 'mathlib-proof')
        self.assertEqual(boundary['native_names'], [
            'GridBoundary.root_pair', 'GridBoundary.exact_shift', 'GridBoundary.commute',
        ])
        displacement = rows['suite/research/s4_grid_relations_20261212/GridDisplacement.lean']
        self.assertEqual(displacement['role'], 'mathlib-proof')
        self.assertEqual(displacement['native_names'], [
            'GridDisplacement.schur', 'GridDisplacement.annihilate', 'GridDisplacement.recycle',
        ])
        profile = rows['suite/research/s4_rank_profile_20261212/OrderedProfile.lean']
        self.assertEqual(profile['role'], 'mathlib-proof')
        self.assertEqual(profile['native_names'], [
            'GridProfile.kernel', 'GridProfile.prefixDecision', 'GridProfile.recover',
        ])
        grid = rows['suite/research/s4_shared_grid_20261212/SharedGrid.lean']
        self.assertEqual(grid['role'], 'mathlib-proof')
        self.assertEqual(grid['native_names'], [
            'SharedGrid.vanishes', 'SharedGrid.diagonal',
            'SharedGrid.independent', 'SharedGrid.ordered',
        ])

    def test_namespace_resolution_keeps_original_query_and_exact_native_name(self):
        rows = gate.registered_mathlib_sources()
        row = next(row for path, row in rows.items() if path.endswith('/RankOneCoordinate.lean'))
        self.assertEqual(row['requested'], ['no_rank_gap_at_centered_slope'])
        self.assertEqual(row['native_names'], ['XedniRankOneCoordinate.no_rank_gap_at_centered_slope'])

    def test_compiled_checks_receive_fully_qualified_names(self):
        rows = gate.registered_mathlib_sources()
        with mock.patch.object(gate, 'check_known_label_project_inputs'), \
             mock.patch.object(gate, 'run', return_value=mock.Mock(stdout='cache')), \
             mock.patch.object(gate, 'check_pinned_mathlib_source', return_value='checked') as check:
            gate.check_registered_mathlib_sources(set(rows))
        actual = {call.args[0]: call.kwargs['exact_names'] for call in check.call_args_list}
        for path, row in rows.items():
            if row['role'] == 'mathlib-proof':
                self.assertEqual(actual[path], frozenset(row['native_names']))

    def test_missing_duplicate_and_unrelated_native_names_are_rejected(self):
        row = next(row for row in self.record['sources'].values() if row['role'] == 'mathlib-proof')
        for names in [[], ['unrelated'] * len(row['requested']), [row['requested'][0]] * len(row['requested'])]:
            row['native_names'] = names
            self.write_manifest()
            with self.assertRaisesRegex(ValueError, 'native theorem identities'):
                gate.registered_mathlib_sources()

    def test_changed_source_and_build_inputs_fail_closed(self):
        source, row = next(iter(self.record['sources'].items()))
        for name in [source, *row['project_inputs']]:
            with self.subTest(path=name):
                file = self.root / name
                old = file.read_bytes()
                file.write_bytes(old + b'\n-- changed\n')
                with self.assertRaisesRegex(ValueError, 'source changed|project input changed'):
                    gate.registered_mathlib_sources()
                file.write_bytes(old)

    def test_registered_proofs_cannot_be_downgraded_to_verifier_code(self):
        row = next(row for row in self.record['sources'].values() if row['role'] == 'mathlib-proof')
        row['role'] = 'verifier-program'
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, 'cannot be reclassified'):
            gate.registered_mathlib_sources()

    def test_dependency_pin_changes_are_not_silent(self):
        self.record['mathlib_revision'] = '0' * 40
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, 'dependency pins'):
            gate.registered_mathlib_sources()

    def test_dropped_project_binding_and_substituted_requests_are_rejected(self):
        source, row = next(iter(self.record['sources'].items()))
        row['project_inputs'].pop(str(Path(source).parent / 'lean-toolchain'))
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, 'inputs incomplete'):
            gate.registered_mathlib_sources()
        row['project_inputs'][str(Path(source).parent / 'lean-toolchain')] = '0' * 64
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, 'project input changed'):
            gate.registered_mathlib_sources()


if __name__ == '__main__':
    unittest.main()
