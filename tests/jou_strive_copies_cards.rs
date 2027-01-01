use super::jou_strive_cards::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn hour_of_need_counts_exiled_creatures_by_their_last_controllers() {
    verify_cost(
        "Hour of Need",
        "Bear Cub",
        [0, 1, 0, 0, 0, 2],
        [0, 1, 0, 0, 0, 1],
        false,
    );
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let missing = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
    group(&mut g, "Hour of Need", &[stolen, other, missing, own]);
    g.move_object(missing, Zone::Hand);
    settle(&mut g);
    for id in [stolen, own, other] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    for (side, n) in [(P, 2), (Q, 1)] {
        let tokens = g.controlled_token_ids(side).collect::<Vec<_>>();
        assert_eq!(tokens.len(), n);
        for id in tokens {
            assert_eq!(stats(&g, id), (4, 4));
            assert!(g.has_subtype(id, "Sphinx"));
            assert_eq!(g.object_view(id).colors, colors::BLUE);
            assert_eq!(g.keywords(id), Keywords::FLYING);
        }
    }
}

#[test]
fn rush_chooses_a_protected_model_on_resolution_and_keeps_the_original_objects() {
    verify_cost(
        "Polymorphous Rush",
        "Bear Cub",
        [0, 1, 0, 0, 0, 2],
        [0, 1, 0, 0, 0, 1],
        true,
    );
    let mut g = scenario(P);
    let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let who = g.object_ref(first);
    g.add_counter(first, CounterKind::PlusOne, 1);
    group(&mut g, "Polymorphous Rush", &[first, second]);
    let mut failed = g.clone();
    failed.move_object(first, Zone::Hand);
    failed.move_object(second, Zone::Hand);
    put(&mut failed, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut failed, Q, "Air Elemental", Zone::Battlefield);
    settle(&mut failed);
    let model = put(&mut g, Q, "Slippery Bogle", Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let pick = Action::ChooseEffectObject {
        object: g.object_ref(model),
    };
    let index = g
        .legal_actions()
        .iter()
        .position(|action| *action == pick)
        .unwrap();
    let mut indexed = scenario(Q);
    indexed.restore(&g.snapshot()).unwrap();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut g, pick);
    assert_eq!(indexed.snapshot(), g.snapshot());
    settle(&mut g);
    g.move_object(model, Zone::Graveyard);
    assert_eq!(who, g.object_ref(first));
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (1, 1));
    for id in [first, second] {
        assert!(g.keywords(id).contains(Keywords::HEXPROOF));
    }
    cleanup(&mut g);
    for id in [first, second] {
        assert!(!g.keywords(id).contains(Keywords::HEXPROOF));
        assert_eq!(stats(&g, id), (3, 3));
    }
}

#[test]
fn twinflame_copies_haste_but_exiles_only_the_original_batch_even_if_stolen() {
    verify_cost(
        "Twinflame",
        "Bear Cub",
        [0, 0, 0, 1, 0, 1],
        [0, 0, 0, 1, 0, 2],
        true,
    );
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let gone = put(&mut g, P, "Air Elemental", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 2);
    group(&mut g, "Twinflame", &[bear, giant, gone]);
    g.move_object(gone, Zone::Hand);
    settle(&mut g);
    let created = g.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(created.len(), 2);
    let mut sizes = created.iter().map(|&id| stats(&g, id)).collect::<Vec<_>>();
    sizes.sort();
    assert_eq!(sizes, [(2, 2), (3, 3)]);
    for &id in &created {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    group(&mut g, "Quasiduplicate", &[created[0]]);
    settle(&mut g);
    let child = g
        .controlled_token_ids(P)
        .find(|id| !created.contains(id))
        .unwrap();
    assert!(g.keywords(child).contains(Keywords::HASTE));
    g.change_controller(g.object_ref(created[1]), Q);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    for id in created {
        assert!(!g.on_battlefield(id));
    }
    for id in [bear, giant, child] {
        assert!(g.on_battlefield(id));
    }
}
