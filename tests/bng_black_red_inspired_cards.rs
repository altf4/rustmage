use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn play(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, target.map(Target::Card));
    id
}
fn aim(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn prepare(g: &mut Game) {
    g.prepare_triggers();
    // A single Sanguimancy in these scenarios draws at most four cards.
    for _ in 0..=4 {
        let Some(action) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
        else {
            return;
        };
        act(g, action);
    }
    panic!("more trigger choices than events");
}
fn untap(g: &mut Game, id: CardId) {
    assert!(g.object_view(id).tapped);
    g.untap_objects(&[id], untap_rules::UntapCause::Effect);
    prepare(g);
}
fn empty(g: &mut Game) {
    for &id in &g.state.players[P.index()].library.clone() {
        g.move_object(id, Zone::Exile);
    }
}
fn expire(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
}

#[test]
fn pseudamma_and_nyx_smith_offer_payment_on_a_real_untap_and_make_copiable_tokens() {
    for (name, subtype, color, cost, size, haste) in [
        (
            "Forlorn Pseudamma",
            "Zombie",
            colors::BLACK,
            [0, 0, 1, 0, 0, 2],
            (2, 2),
            false,
        ),
        (
            "Satyr Nyx-Smith",
            "Elemental",
            colors::RED,
            [0, 0, 0, 1, 0, 2],
            (3, 1),
            true,
        ),
    ] {
        let mut g = scenario(P);
        let creature = play(&mut g, name, None);
        settle(&mut g);
        assert_eq!(stats(&g, creature), (2, 1));
        assert_eq!(g.keywords(creature).contains(Keywords::HASTE), haste);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let black = put(&mut g, Q, "Pain Seer", Zone::Battlefield);
        let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        assert_eq!(g.can_block_pair(bear, creature), haste);
        assert!(g.can_block_pair(black, creature));
        assert!(g.can_block_pair(artifact, creature));
        play(&mut g, "Cerulean Wisps", Some(creature));
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        g.tap_objects_as(P, &[creature]);
        play(&mut g, "Cerulean Wisps", Some(creature));
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(creature, Zone::Exile);
        passes(&mut g);
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 3],
            },
        );
        let mut decline = g.clone();
        branch(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.controlled_token_ids(P).count(), 0);
        branch(&mut g, Action::PayResolutionMana { payment: cost });
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), 1);
        let token = g.controlled_token_ids(P).next().unwrap();
        play(&mut g, "Quasiduplicate", Some(token));
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), 2);
        for id in g.controlled_token_ids(P) {
            assert_eq!(g.object_view(id).kinds, CREATURE_KIND | ENCHANTMENT_KIND);
            assert_eq!(g.object_view(id).colors, color);
            assert!(g.has_subtype(id, subtype));
            assert_eq!(stats(&g, id), size);
            assert_eq!(g.keywords(id).contains(Keywords::HASTE), haste);
        }
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        assert_eq!(
            g.legal_actions().contains(&Action::Attack { card: token }),
            haste
        );
    }
}

#[test]
fn spiritbinder_pays_for_another_creature_then_exiles_exactly_the_doubled_batch() {
    let mut g = scenario(P);
    let binder = put(&mut g, P, "Felhide Spiritbinder", Zone::Battlefield);
    let model = put(&mut g, Q, "Elvish Visionary", Zone::Battlefield);
    g.add_counter(model, CounterKind::PlusOne, 3);
    g.tap_objects_as(Q, &[model]);
    put(&mut g, P, "Doubling Season", Zone::Battlefield);
    g.tap_objects_as(P, &[binder]);
    untap(&mut g, binder);
    reject(&mut g, aim(binder));
    branch(&mut g, aim(model));
    let mut gone = g.clone();
    gone.move_object(model, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.controlled_token_ids(P).count(), 0);
    assert_eq!(gone.state.players[P.index()].mana, [8; 6]);
    g.move_object(binder, Zone::Exile);
    passes(&mut g);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.controlled_token_ids(P).count(), 0);
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    prepare(&mut g);
    settle(&mut g);
    let batch = g.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(batch.len(), 2);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    play(&mut g, "Quasiduplicate", Some(batch[0]));
    passes(&mut g);
    prepare(&mut g);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 4);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 4);
    for id in g.controlled_token_ids(P) {
        assert_eq!(stats(&g, id), (1, 1));
        assert_eq!(g.object_view(id).kinds, CREATURE_KIND | ENCHANTMENT_KIND);
        assert!(!g.object_view(id).tapped);
        assert_eq!(
            g.keywords(id).contains(Keywords::HASTE),
            batch.contains(&id)
        );
    }
    g.change_controller(g.object_ref(batch[0]), Q);
    g.begin_step(Step::End);
    prepare(&mut g);
    settle(&mut g);
    for id in batch {
        assert!(!g.on_battlefield(id));
    }
    assert!(g.on_battlefield(model));
    assert_eq!(g.controlled_token_ids(P).count(), 2);
}

#[test]
fn warchanters_upkeep_trigger_can_grant_itself_or_an_ally_intimidate_for_one_turn() {
    let mut g = scenario(Q);
    let chanter = put(&mut g, P, "Warchanter of Mogis", Zone::Battlefield);
    let friend = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.tap_objects_as(P, &[chanter]);
    expire(&mut g);
    assert_eq!(g.state.step, Step::Upkeep);
    reject(&mut g, aim(foe));
    for card in [friend, chanter] {
        let mut chosen = g.clone();
        branch(&mut chosen, aim(card));
        let mut lost = chosen.clone();
        lost.change_controller(lost.object_ref(card), Q);
        settle(&mut lost);
        lost.change_controller(lost.object_ref(card), P);
        assert!(lost.can_block_pair(foe, card));
        settle(&mut chosen);
        assert!(!chosen.can_block_pair(foe, card));
        expire(&mut chosen);
        assert!(chosen.observe(P).self_granted_abilities.is_none());
    }
}

#[test]
fn pain_seer_reveals_but_never_draws_including_zero_and_variable_costs() {
    for (name, loss) in [
        (Some("Hill Giant"), 4),
        (Some("Forest"), 0),
        (Some("Exsanguinate"), 2),
        (None, 0),
    ] {
        let mut g = scenario(Q);
        empty(&mut g);
        let top = name.map(|name| put(&mut g, P, name, Zone::Library));
        let seer = put(&mut g, P, "Pain Seer", Zone::Battlefield);
        put(&mut g, Q, "Fate Unraveler", Zone::Battlefield);
        g.tap_objects_as(P, &[seer]);
        expire(&mut g);
        assert_eq!(g.state.step, Step::Upkeep);
        settle(&mut g);
        assert!(g.outcome().is_none());
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
        assert_eq!(g.state.players[P.index()].life, 20 - loss);
        let view = g.observe(Q);
        assert_eq!(view.last_library_reveal.is_some(), top.is_some());
        if let Some(top) = top {
            assert_eq!(g.object_view(top).zone, Zone::Hand);
            let reveal = view.last_library_reveal.unwrap();
            assert_eq!(reveal.source, g.object_ref(seer));
            assert_eq!(reveal.revealed.card, g.object_view(top).card);
            assert!(reveal.drawn.is_none());
            assert!(view.known_hand.contains(&g.object_ref(top)));
        }
    }
}

#[test]
fn servant_taps_only_when_regenerated_and_gains_the_actual_life_lost_on_untap() {
    let mut g = scenario(P);
    let servant = put(&mut g, P, "Servant of Tymaret", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: servant,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert!(!g.object_view(servant).tapped);
    play(&mut g, "Murder", Some(servant));
    settle(&mut g);
    assert!(g.on_battlefield(servant));
    untap(&mut g, servant);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.state.players[Q.index()].life, 19);
    g.tap_objects_as(P, &[servant]);
    untap(&mut g, servant);
    let mut prevented = g.clone();
    put(&mut prevented, Q, "Enduring Angel", Zone::Battlefield);
    prevented.state.players[Q.index()].life = 1;
    settle(&mut prevented);
    assert_eq!(prevented.state.players[P.index()].life, 21);
    assert_eq!(prevented.state.players[Q.index()].life, 3);
    put(&mut g, P, "Bloodletter of Aclazotz", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn sanguimancy_samples_black_devotion_on_resolution_and_fate_unraveler_sees_each_draw() {
    let mut g = scenario(P);
    let hag = put(&mut g, Q, "Fate Unraveler", Zone::Battlefield);
    let own = put(&mut g, P, "Fate Unraveler", Zone::Battlefield);
    play(&mut g, "Sanguimancy", None);
    g.move_object(own, Zone::Exile);
    let mut zero = g.clone();
    settle(&mut zero);
    assert_eq!(zero.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(zero.state.players[P.index()].life, 20);
    put(&mut g, P, "Elite Headhunter", Zone::Battlefield);
    let mut short = g.clone();
    empty(&mut short);
    put(&mut short, P, "Forest", Zone::Library);
    settle(&mut short);
    assert!(short.outcome().is_some());
    passes(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 4);
    assert_eq!(g.state.players[P.index()].life, 16);
    prepare(&mut g);
    assert_eq!(g.state.stack.len(), 4);
    g.move_object(hag, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 12);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn lich_replaces_sanguimancy_draw_without_preventing_life_loss_or_triggering_unraveler() {
    let mut g = scenario(P);
    put(&mut g, Q, "Fate Unraveler", Zone::Battlefield);
    put(&mut g, P, "Underrealm Lich", Zone::Battlefield);
    let chosen = put(&mut g, P, "Shock", Zone::Library);
    play(&mut g, "Sanguimancy", None);
    passes(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    branch(&mut g, Action::SelectLibrary { card: chosen });
    settle(&mut g);
    assert_eq!(g.object_view(chosen).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[P.index()].life, 19);
}
