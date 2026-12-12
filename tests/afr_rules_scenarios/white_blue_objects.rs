//! Exact reincarnations, name changes and entry replacement choices during resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(GRAVE_CREATURE)),
        &[Instruction::ReturnTargetAndGainToughness],
    ),
    ..CardRules::EMPTY
};
const ENTREE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn returning_a_creature_gains_its_actual_toughness_after_every_as_entry_choice() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &RETURN), (Card::GrizzlyBears, &ENTREE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let subject = spawn(&mut root, p, Card::GrizzlyBears, Zone::Graveyard);
    let other = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Graveyard);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    assert_eq!(root.object_view(subject).toughness, 2);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(subject),
        },
    );
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    if root.state.announcing.is_some() {
        pay(&mut root);
    }
    let old_life = root.state.players[p.index()].life;
    let mut stale = root.clone();
    stale.move_object(subject, Zone::Exile);
    stale.move_object(subject, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, old_life);
    assert_eq!(stale.object_view(subject).zone, Zone::Graveyard);
    pass_pair(&mut root);
    assert_eq!(root.state.players[p.index()].life, old_life);
    let point = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    drop(root);
    let color = Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(ChoiceColor::Blue),
    };
    let index = raw
        .legal_actions()
        .iter()
        .position(|a| a == &color)
        .unwrap();
    act(&mut raw, color);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(subject).zone, Zone::Battlefield);
    assert_eq!(raw.stats(subject).toughness, 4);
    assert_eq!(raw.state.players[p.index()].life, old_life + 4);
    indexed.restore(&point).unwrap();
    assert_eq!(indexed.snapshot(), point);
}

const ANY_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &ANY_PERMANENT,
            predicate: &TargetPredicate::WithoutName("Goblin Piker"),
        })),
        program: &[Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
fn activate(game: &mut Game, source: CardId, target: CardId) {
    choose(
        game,
        |a| matches!(a, Action::Activate { card, ability:0, target:Some(Target::Card(id)), .. } if *card==source && *id==target),
    );
}
#[test]
fn name_restrictions_exclude_every_matching_name_even_after_an_in_place_copy() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNTAP)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let legal = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let a = spawn(&mut root, p, Card::GoblinPiker, Zone::Battlefield);
    let b = spawn(&mut root, p.other(), Card::GoblinPiker, Zone::Battlefield);
    for forbidden in [a, b] {
        assert!(!root.legal_actions().iter().any(|act|matches!(act,Action::Activate{card,target:Some(Target::Card(id)),..} if *card==source && *id==forbidden)));
    }
    let mut self_target = root.clone();
    activate(&mut self_target, source, source);
    assert!(self_target.object_view(source).tapped);
    settle(&mut self_target);
    assert!(!self_target.object_view(source).tapped);
    root.tap_objects_as(p.other(), &[legal]);
    activate(&mut root, source, legal);
    let mut renamed = root.clone();
    renamed.apply_temporary_copy(
        renamed.object_ref(legal),
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::Permanent,
    );
    settle(&mut renamed);
    assert!(renamed.object_view(legal).tapped);
    settle(&mut root);
    assert!(!root.object_view(legal).tapped);
}

const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::ChooseHalfRoundedUp {
            players: PlayerSet::Controller,
            kind: EffectChoiceKind::ReturnTargetPlayersCreatures,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
#[test]
fn caster_selects_half_the_target_players_creatures_together_ignoring_their_hexproof() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &SPLIT), (Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P1;
    for total in 0usize..=4 {
        let mut game = scenario(p);
        let own = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let land = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
        let creatures: Vec<_> = (0..total)
            .map(|index| {
                let id = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
                if index == 0 {
                    game.state.objects[id as usize].owner = p;
                }
                id
            })
            .collect();
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(p.other())));
        pass_pair(&mut game);
        let to_return = total.div_ceil(2);
        if to_return > 0 {
            let choice = game.observe(p).effect_choice.unwrap();
            assert_eq!(game.actor(), Some(p));
            assert_eq!(choice.required[p.index()], to_return as u32);
            for id in [own, land] {
                let reference = game.object_ref(id);
                reject(&mut game, Action::ChooseEffectObject { object: reference });
            }
            let save = game.snapshot();
            let mut other = game.clone();
            for (index, &id) in creatures[..to_return].iter().enumerate() {
                let action = Action::ChooseEffectObject {
                    object: game.object_ref(id),
                };
                let pos = other
                    .legal_actions()
                    .iter()
                    .position(|a| a == &action)
                    .unwrap();
                act(&mut game, action.clone());
                other.apply_index(p, other.revision(), pos).unwrap();
                if index + 1 < to_return {
                    reject(&mut game, action);
                    assert!(creatures.iter().all(|&id| game.on_battlefield(id)));
                }
            }
            assert_eq!(other.snapshot(), game.snapshot());
            other.restore(&save).unwrap();
            assert!(creatures.iter().all(|&id| other.on_battlefield(id)));
        }
        assert_eq!(game.state.pending, Pending::Priority);
        for (index, &id) in creatures.iter().enumerate() {
            assert_eq!(
                game.object_view(id).zone,
                if index < to_return {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                }
            );
        }
        if total > 0 {
            assert_eq!(game.object_view(creatures[0]).owner, p);
        }
        assert!(game.on_battlefield(own));
    }
}
const EXCHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExchangeHandAndLibrary,
            Instruction::ShuffleYourLibrary,
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn hand_library_exchange_moves_cards_without_draws_or_discards_even_with_an_empty_zone() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXCHANGE)]);
    let p = Player::P0;
    for (in_hand, in_library) in [(3, 2), (0, 4), (3, 0), (0, 0)] {
        let mut root = scenario(p);
        let library = root.state.players[p.index()].library.clone();
        for id in library {
            root.move_object(id, Zone::Graveyard);
        }
        let hand: Vec<_> = (0..in_hand)
            .map(|_| put(&mut root, p, "Goblin Piker", Zone::Hand))
            .collect();
        let library: Vec<_> = (0..in_library)
            .map(|_| put(&mut root, p, "Shivan Dragon", Zone::Library))
            .collect();
        let unused = put(&mut root, p.other(), "Bear Cub", Zone::Hand);
        let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
        cast(&mut root, spell, None);
        let save = root.snapshot();
        let mut replay = root.clone();
        settle(&mut root);
        assert!(
            hand.iter()
                .all(|&id| root.object_view(id).zone == Zone::Library)
        );
        assert!(
            library
                .iter()
                .all(|&id| root.object_view(id).zone == Zone::Hand)
        );
        assert_eq!(root.object_view(unused).zone, Zone::Hand);
        assert_eq!(root.hand_count(p), in_library);
        assert_eq!(root.state.players[p.index()].library.len(), in_hand);
        assert_eq!(root.state.players[p.index()].cards_drawn_this_turn, 0);
        assert!(root.observe(p.other()).known_hand.is_empty());
        settle(&mut replay);
        assert_eq!(root.snapshot(), replay.snapshot());
        replay.restore(&save).unwrap();
        if let Some(&id) = hand.first() {
            struct Reset;
            impl Drop for Reset {
                fn drop(&mut self) {
                    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
                }
            }
            let _reset = Reset;
            zone_replacements::TEST_PREVENT_ZONE_MOVE
                .with(|cell| cell.set(Some(replay.object_ref(id))));
            settle(&mut replay);
            assert!(
                hand.iter()
                    .all(|&i| replay.object_view(i).zone == Zone::Hand)
            );
            assert!(
                library
                    .iter()
                    .all(|&i| replay.object_view(i).zone == Zone::Library)
            );
        }
    }
}

const PERSUASION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::ReturnToHand,
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::OwnerLibrary,
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::GainControlUntilEndOfNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn the_library_choice_belongs_to_the_owner_and_temporary_control_ends_after_the_casters_next_turn()
{
    let _rules = fixture_rules::activate(&[(Card::Divination, &PERSUASION)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let target = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    cast(&mut root, spell, Some(Target::Card(target)));
    let save = root.snapshot();
    let mut short = root.clone();
    short.state.rng = rustmage_core::rng::Rng(20);
    pass_pair(&mut short);
    assert_eq!(short.object_view(target).zone, Zone::Hand);
    let mut options = root.clone();
    options.state.rng = rustmage_core::rng::Rng(26);
    // The creature is controlled by an opponent, but its owner is the caster.
    options.state.objects[target as usize].owner = p;
    pass_pair(&mut options);
    assert_eq!(options.actor(), Some(p));
    let point = options.snapshot();
    let before = options.object_ref(target);
    act(
        &mut options,
        Action::ChooseLibraryDestination {
            object: before,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(
        options.state.players[p.index()].library.first(),
        Some(&target)
    );
    options.restore(&point).unwrap();
    act(
        &mut options,
        Action::ChooseLibraryDestination {
            object: before,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(options.top_library_card(p), Some(target));
    root.state.rng = rustmage_core::rng::Rng(17);
    pass_pair(&mut root);
    assert_eq!(root.object_view(target).controller, p);
    let mut blinked = root.clone();
    blinked.move_object(target, Zone::Exile);
    blinked.move_object(target, Zone::Battlefield);
    assert_eq!(blinked.object_view(target).controller, p.other());
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p);
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p);
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p.other());
    root.restore(&save).unwrap();
    let rolls = root.state.rng;
    root.move_object(target, Zone::Graveyard);
    settle(&mut root);
    assert_eq!(root.state.rng, rolls);
}
