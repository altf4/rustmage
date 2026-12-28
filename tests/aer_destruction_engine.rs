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
            Instruction::DestroyTargetsRememberActualControllers,
            Instruction::ReplaceRememberedDestructionsFromLibraries(1 | 16),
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
fn a_protective_aura_sacrifice_supplies_no_creativity_library_result() {
    let effect = Card::from_name("By Force").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &REPLACE_DESTROYED)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, effect, Zone::Hand);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let aura = put(&mut game, P, "Harmonious Emergence", Zone::Hand);
    let candidate = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let land_ref = game.object_ref(land);

    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).kinds & 3, 3);
    assert_eq!(game.object_view(aura).attached_to, Some(land_ref));

    let libraries = [P, Q].map(|player| game.state.players[player.index()].library.clone());
    let rng = game.state.rng;
    cast_with_x(&mut game, spell, &[land]);
    pass_pair(&mut game);
    assert_eq!(game.object_ref(land), land_ref);
    assert!(game.on_battlefield(land));
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(candidate).zone, Zone::Library);
    for (player, library) in [P, Q].into_iter().zip(libraries) {
        assert_eq!(game.state.players[player.index()].library, library);
        assert!(game.observe(player).zone_reveals.is_empty());
    }
    assert_eq!(game.state.rng, rng);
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

const CREATURES_TO_SACRIFICE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const CHOOSE_SACRIFICES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures,
            players: PlayerSet::Opponent,
            filter: CREATURES_TO_SACRIFICE,
            amount: 2,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

fn sacrifice(game: &Game, card: CardId) -> Action {
    Action::Sacrifice {
        object: game.object_ref(card),
    }
}

#[test]
fn choose_artifact_and_nonartifact_creatures_before_one_sacrifice_batch() {
    let effect = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &CHOOSE_SACRIFICES)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, effect, Zone::Hand);
    let artifact_creature = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let other_artifact_creature = put(&mut game, Q, "Foundry Inspector", Zone::Battlefield);
    let plain_creature = put(&mut game, Q, "Cruel Celebrant", Zone::Battlefield);
    let other_plain_creature = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let noncreature = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let foreign = put(&mut game, P, "Gingerbrute", Zone::Battlefield);

    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let artifact = sacrifice(&game, artifact_creature);
    let plain = sacrifice(&game, plain_creature);
    let mut artifact_first = game.clone();
    act(&mut artifact_first, artifact.clone());
    assert!(
        artifact_first.on_battlefield(artifact_creature),
        "first pick is only a commitment"
    );
    assert!(artifact_first.on_battlefield(plain_creature));
    let duplicate_group = sacrifice(&artifact_first, other_artifact_creature);
    reject(&mut artifact_first, duplicate_group);
    act(&mut artifact_first, plain.clone());

    for invalid in [noncreature, foreign] {
        let action = sacrifice(&game, invalid);
        reject(&mut game, action);
    }
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &plain)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, plain);
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert!(indexed.on_battlefield(plain_creature));

    assert!(game.on_battlefield(plain_creature));
    let duplicate_group = sacrifice(&game, other_plain_creature);
    reject(&mut game, duplicate_group);
    reject(&mut game, Action::DeclineEffectPayment);
    act(&mut game, artifact);

    for branch in [&mut game, &mut artifact_first] {
        finish_triggers(branch);
        for card in [artifact_creature, plain_creature] {
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        }
        for card in [
            other_artifact_creature,
            other_plain_creature,
            noncreature,
            foreign,
        ] {
            assert!(branch.on_battlefield(card));
        }
        assert_eq!(branch.state.players[P.index()].life, 18);
        assert_eq!(branch.state.players[Q.index()].life, 22);
    }
}

#[test]
fn grouped_sacrifice_takes_one_available_creature_with_no_legal_other_group() {
    let effect = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &CHOOSE_SACRIFICES)]);
    for creature in ["Gingerbrute", "Walking Corpse"] {
        let mut game = scenario(P);
        let spell = spawn(&mut game, P, effect, Zone::Hand);
        let first = put(&mut game, Q, creature, Zone::Battlefield);
        let second = put(&mut game, Q, creature, Zone::Battlefield);
        let noncreature = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let invalid = sacrifice(&game, noncreature);
        reject(&mut game, invalid);
        let action = sacrifice(&game, first);
        act(&mut game, action);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert!(game.on_battlefield(second));
        assert!(game.on_battlefield(noncreature));
    }
}

#[test]
fn grouped_sacrifice_respects_opponent_caused_sacrifice_prohibition() {
    let effect = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &CHOOSE_SACRIFICES)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, effect, Zone::Hand);
    let walker = put(
        &mut game,
        Q,
        "Tamiyo, Collector of Tales",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let artifact = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let creature = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.on_battlefield(artifact));
    assert!(game.on_battlefield(creature));
}
