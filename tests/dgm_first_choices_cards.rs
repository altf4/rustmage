use crate::{
    activation,
    flows::{advance, start_step},
    forks::branch,
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library};
use rustmage::CardName;
use rustmage_core::{cards::*, engine::*, rng::Rng};

fn name(value: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(value).unwrap()),
    }
}

#[test]
fn council_names_a_spell_publicly_and_reduces_normal_and_overload_costs() {
    let mut g = scenario(P);
    let council = put(&mut g, P, "Council of the Absolute", Hand);
    cast(&mut g, council, None);
    passes(&mut g);
    reject(&mut g, name("Bear Cub"));
    reject(&mut g, name("Mountain"));
    assert!(g.legal_actions().contains(&name("Black Lotus")));
    branch(&mut g, name("Dragonshift"));
    assert_eq!(stats(&g, council), (2, 4));
    for player in [P, Q] {
        let view = g.observe(player);
        let source = view.objects.iter().find(|o| o.id == council).unwrap();
        assert_eq!(
            source.entry_choice,
            Some(EntryChoiceValue::CardName(
                CardName::from_name("Dragonshift").unwrap()
            ))
        );
    }
    let mine = put(&mut g, P, "Dragonshift", Hand);
    let theirs = put(&mut g, Q, "Dragonshift", Hand);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let overload = |card| Action::AnnounceOverload {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let mut rival = g.clone();
    act(&mut rival, Action::Pass);
    reject(&mut rival, Action::AnnounceCast { card: theirs });
    reject(&mut rival, overload(theirs));
    rival.move_object(council, Graveyard);
    cast(&mut rival, theirs, Some(Target::Card(bear)));
    settle(&mut rival);
    assert_eq!(stats(&rival, bear), (4, 4));

    let mut normal = g.clone();
    normal.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut normal, Action::AnnounceCast { card: mine });
    normal.state.players[P.index()].mana = [0, 1, 0, 1, 0, 0];
    cast(&mut normal, mine, Some(Target::Card(council)));
    assert_eq!(normal.state.players[P.index()].mana, [0; 6]);
    settle(&mut normal);
    assert_eq!(stats(&normal, council), (4, 4));
    let payment = [0, 2, 0, 2, 0, 1];
    g.state.players[P.index()].mana = payment;
    act(&mut g, overload(mine));
    branch(&mut g, Action::PayCosts { payment });
    settle(&mut g);
    assert_eq!(stats(&g, council), (4, 4));
}

#[test]
fn council_prohibits_only_the_selected_split_half() {
    let mut g = scenario(P);
    let council = put(&mut g, P, "Council of the Absolute", Hand);
    cast(&mut g, council, None);
    passes(&mut g);
    act(&mut g, name("Fire"));
    act(&mut g, Action::Pass);
    let card = put(&mut g, Q, "Fire // Ice", Hand);
    let split = |half| Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    reject(&mut g, split(SplitHalf::Left));
    branch(&mut g, split(SplitHalf::Right));
    act(&mut g, target_card(council));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(council).tapped);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
}

#[test]
fn deadbridge_mills_ten_then_samples_only_its_own_graveyard_on_upkeep() {
    let mut g = scenario(P);
    let chant = put(&mut g, P, "Deadbridge Chant", Hand);
    let rival = put(&mut g, Q, "Bear Cub", Graveyard);
    let creatures = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Library));
    let bottom = g.state.players[P.index()].library[0];
    cast(&mut g, chant, None);
    settle(&mut g);
    assert_eq!(&g.state.players[P.index()].library[..], &[bottom]);
    assert_eq!(g.state.players[Q.index()].library.len(), 8);
    let milled: Vec<_> = g
        .state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| (o.owner == P && o.zone == Graveyard).then_some(i as CardId))
        .collect();
    assert_eq!(milled.len(), 10);
    for id in creatures {
        assert!(milled.contains(&id));
    }
    let mut opposite = g.clone();
    opposite.state.active = Q;
    start_step(&mut opposite, Step::Upkeep);
    assert!(opposite.state.stack.is_empty());

    // SplitMix seeds 2 and 7 choose a Forest and a Bear Cub respectively.
    for seed in [2, 7] {
        let mut upkeep = g.clone();
        upkeep.state.rng = Rng(seed);
        let mut expected = upkeep.state.rng;
        let selected = milled[expected.below(10) as usize];
        start_step(&mut upkeep, Step::Upkeep);
        assert_eq!(upkeep.state.rng, Rng(seed));
        assert!(upkeep.state.stack[0].targets.is_empty());
        act(&mut upkeep, Action::Pass);
        branch(&mut upkeep, Action::Pass);
        assert_eq!(upkeep.state.rng, expected);
        assert_eq!(upkeep.object_view(rival).zone, Graveyard);
        for &id in &milled {
            if id != selected {
                assert_eq!(upkeep.object_view(id).zone, Graveyard);
            }
        }
        if seed == 7 {
            assert!(creatures.contains(&selected));
            assert_eq!(upkeep.object_view(selected).zone, Battlefield);
        } else {
            assert_eq!(upkeep.object_view(selected).zone, Hand);
            assert!(
                upkeep
                    .observe(Q)
                    .known_hand
                    .contains(&upkeep.object_ref(selected))
            );
        }
    }
}

#[test]
fn goblin_test_pilot_can_hit_itself_or_either_player_and_locks_its_public_target() {
    let mut g = scenario(P);
    let pilot = put(&mut g, P, "Goblin Test Pilot", Hand);
    cast(&mut g, pilot, None);
    settle(&mut g);
    assert_eq!(stats(&g, pilot), (0, 2));
    assert!(g.keywords(pilot).contains(Keywords::FLYING));
    reject(&mut g, activation(pilot, 0));
    for _ in 0..2 {
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
    }
    advance(&mut g, |g| {
        g.state.active == P && g.state.step == Step::Main1
    });
    let protected = put(&mut g, Q, "Cerulean Drake", Battlefield);
    // The first samples for these seeds cover the three legal indices exactly once.
    let mut seen = Vec::new();
    for seed in [3, 0, 1] {
        let mut sample = g.clone();
        sample.state.rng = Rng(seed);
        let mut expected = sample.state.rng;
        expected.below(3);
        branch(&mut sample, activation(pilot, 0));
        pay_if_pending(&mut sample);
        assert!(sample.object_view(pilot).tapped);
        let bound = sample.state.stack[0].targets[0];
        assert_eq!(sample.observe(Q).stack[0].targets[0], bound);
        assert!(!seen.contains(&bound.target));
        seen.push(bound.target);
        if bound.target == Target::Card(pilot) {
            let mut stale = sample.clone();
            stale.move_object(pilot, Hand);
            settle(&mut stale);
            assert_eq!(stale.state.rng, expected);
            for player in [P, Q] {
                assert_eq!(stale.state.players[player.index()].life, 20);
            }
        }
        settle(&mut sample);
        assert_eq!(sample.state.rng, expected);
        assert_eq!(sample.object_view(protected).damage, 0);
        match bound.target {
            Target::Player(player) => assert_eq!(sample.state.players[player.index()].life, 18),
            Target::Card(card) if card == pilot => {
                assert_eq!(sample.object_view(pilot).zone, Graveyard)
            }
            target => panic!("unexpected test pilot target {target:?}"),
        }
    }
}
