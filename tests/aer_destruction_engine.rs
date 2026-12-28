//! Aether Revolt effects that inspect or move several players' exact objects.
use crate::support::*;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const REPLACE_DESTROYED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::TargetsExactlyX,
            Instruction::DestroyTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5487)),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_with_x(game: &mut Game, card: CardId, targets: &[CardId]) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::ChooseX {
            value: targets.len() as u32,
        },
    );
    for &target in targets {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn finish_triggers(game: &mut Game) {
    for _ in 0..24 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("pending {:?}", game.state.pending);
}

#[test]
fn only_actually_destroyed_permanents_supply_simultaneous_entries_before_shuffling() {
    let effect = Card::from_name("By Force").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &REPLACE_DESTROYED)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, effect, Zone::Hand);
    let own_victim = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let opposing_victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let protected = put(&mut game, P, "Darksteel Ingot", Zone::Battlefield);
    let copy_donor = put(&mut game, Q, "Soul Warden", Zone::Battlefield);
    put(&mut game, P, "Rest in Peace", Zone::Battlefield);

    let hidden_own = put(&mut game, P, "Llanowar Elves", Zone::Library);
    let own_entry = put(&mut game, P, "Essence Warden", Zone::Library);
    let top_own = put(&mut game, P, "Island", Zone::Library);
    let hidden_opposing = put(&mut game, Q, "Walking Corpse", Zone::Library);
    let opposing_entry = put(&mut game, Q, "Mirror Image", Zone::Library);
    let top_opposing = put(&mut game, Q, "Plains", Zone::Library);

    cast_with_x(&mut game, spell, &[own_victim, protected, opposing_victim]);
    let rng = game.state.rng;
    pass_pair(&mut game);
    assert!(game.on_battlefield(protected));
    for card in [own_victim, opposing_victim] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(
        game.state.pending,
        Pending::EntryCopy { player: Q },
        "one actual destruction per controller reveals one entrant apiece"
    );
    let expected_reveals = [top_own, own_entry, top_opposing, opposing_entry]
        .map(|id| game.state.objects[id as usize].card);
    for viewer in [P, Q] {
        assert_eq!(
            game.observe(viewer)
                .zone_reveals
                .into_iter()
                .map(|reveal| reveal.card)
                .collect::<Vec<_>>(),
            expected_reveals,
        );
    }
    for card in [top_own, top_opposing, hidden_own, hidden_opposing] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
    assert_eq!(game.state.rng, rng);
    for card in [own_entry, opposing_entry] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }

    let object = Some(game.object_ref(copy_donor));
    let action = Action::ChooseEntryCopy { object };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    act(&mut game, action);
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert_eq!(indexed.state.rng, rng);

    for card in [own_entry, opposing_entry] {
        assert!(game.on_battlefield(card));
    }
    assert_ne!(game.state.rng, rng);
    finish_triggers(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[Q.index()].life, 23);
}

#[test]
fn multiple_destructions_reveal_only_first_matches_and_shuffle_an_empty_result() {
    let effect = Card::from_name("By Force").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &REPLACE_DESTROYED)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, effect, Zone::Hand);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let hidden = put(&mut game, P, "Walking Corpse", Zone::Library);
    let second_hit = put(&mut game, P, "Mind Stone", Zone::Library);
    let second_decoy = put(&mut game, P, "Mountain", Zone::Library);
    let first_hit = put(&mut game, P, "Hill Giant", Zone::Library);
    let top = put(&mut game, P, "Island", Zone::Library);

    cast_with_x(&mut game, spell, &[first, second, opposing]);
    let q_library = game.state.players[Q.index()].library.clone();
    let q_cards = q_library
        .iter()
        .rev()
        .map(|&id| game.state.objects[id as usize].card)
        .collect::<Vec<_>>();
    let mut rng = game.state.rng;
    let mut p_expected = game.state.players[P.index()].library.clone();
    p_expected.retain(|id| ![first_hit, second_hit].contains(id));
    rng.shuffle(&mut p_expected);
    let mut q_expected = q_library;
    rng.shuffle(&mut q_expected);
    pass_pair(&mut game);
    assert!(game.on_battlefield(first_hit));
    assert!(game.on_battlefield(second_hit));
    assert_eq!(game.object_view(hidden).zone, Zone::Library);
    let expected = [top, first_hit, top, second_decoy, second_hit]
        .into_iter()
        .map(|id| game.state.objects[id as usize].card)
        .chain(q_cards)
        .collect::<Vec<_>>();
    assert_eq!(
        game.observe(Q)
            .zone_reveals
            .into_iter()
            .map(|reveal| reveal.card)
            .collect::<Vec<_>>(),
        expected,
    );
    assert_eq!(game.state.players[P.index()].library, p_expected);
    assert_eq!(game.state.players[Q.index()].library, q_expected);
    assert_eq!(game.state.rng, rng);
}
