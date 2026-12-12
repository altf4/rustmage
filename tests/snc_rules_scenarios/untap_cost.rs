//! Untap payments use the exact controlled group after the mana window.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use std::num::NonZeroU16;

const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const TWO_WHITE: Mana = [2, 0, 0, 0, 0, 0];
const FIVE_WHITE: Mana = [5, 0, 0, 0, 0, 0];
const SPIRIT: Card = Card::from_catalogue_id(5342);

const fn untap_ability(
    amount: u16,
    colored: Mana,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored,
            tap: true,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::UntapCreatures(NonZeroU16::new(amount).unwrap()),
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
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}

const ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        untap_ability(
            1,
            WHITE,
            &[Instruction::CreateTokens {
                token: SPIRIT,
                amount: 1,
                tapped: false,
            }],
        ),
        untap_ability(2, TWO_WHITE, &[Instruction::Draw(PlayerSet::Controller, 1)]),
        untap_ability(15, FIVE_WHITE, &[Instruction::WinGame]),
    ],
    ..CardRules::EMPTY
};
const LOCKED_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(UntapRestriction::All)],
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn untap(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

#[test]
fn a_creature_can_tap_for_mana_then_be_untapped_for_the_same_cost() {
    let player = Player::P0;
    let fountain = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(fountain, &ARTIFACT)]);
    let mut game = scenario(player);
    game.state.players[player.index()].mana = WHITE;
    let source = spawn(&mut game, player, fountain, Zone::Battlefield);
    let mana_creature = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[opponent as usize].tapped = true;

    act(&mut game, activate(source, 0));
    assert!(!game.object_view(source).tapped);
    assert_eq!(game.state.pending, Pending::PayCosts { player });
    reject(&mut game, Action::PayCosts { payment: WHITE });
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == mana_creature),
    );
    act(&mut game, Action::PayCosts { payment: WHITE });
    assert!(game.object_view(source).tapped);
    assert!(game.object_view(mana_creature).tapped);
    assert!(!game.legal_actions().contains(&Action::Pass));
    assert!(game.state.stack.iter().all(|item| item.targets.is_empty()));
    let opponent_choice = untap(&game, opponent);
    reject(&mut game, opponent_choice);
    let creature_choice = untap(&game, mana_creature);
    act(&mut game, creature_choice);
    assert!(!game.object_view(mana_creature).tapped);
    settle(&mut game);
    assert!(game.state.objects.iter().any(|object| {
        object.controller == player && object.zone == Zone::Battlefield && object.is_token()
    }));
}

#[test]
fn an_animated_source_can_pay_its_tap_and_untap_and_stun_can_replace_another_untap() {
    let player = Player::P0;
    let fountain = Card::from_name("Mazemind Tome").unwrap();
    let locked = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(fountain, &ARTIFACT), (locked, &LOCKED_CREATURE)]);
    let mut game = scenario(player);
    game.state.players[player.index()].mana = TWO_WHITE;
    let source = spawn(&mut game, player, fountain, Zone::Battlefield);
    let stunned = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let locked = spawn(&mut game, player, locked, Zone::Battlefield);
    for id in [stunned, locked] {
        game.state.objects[id as usize].tapped = true;
        game.add_counter(id, CounterKind::Stun, 1);
    }
    reject(&mut game, activate(source, 1));

    let source_ref = game.object_ref(source);
    game.change_object_form(
        source_ref,
        AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    act(&mut game, activate(source, 1));
    act(&mut game, Action::PayCosts { payment: TWO_WHITE });
    let source_choice = untap(&game, source);
    let stunned_choice = untap(&game, stunned);
    let locked_choice = untap(&game, locked);
    reject(&mut game, locked_choice);
    act(&mut game, source_choice.clone());
    reject(&mut game, source_choice);
    assert!(game.object_view(source).tapped);

    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == stunned_choice)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game;
    act(&mut raw, stunned_choice.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, stunned_choice);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert!(!indexed.object_view(source).tapped);
    assert!(indexed.object_view(stunned).tapped);
    assert_eq!(indexed.counter_count(stunned, CounterKind::Stun), 0);
    assert_eq!(indexed.counter_count(locked, CounterKind::Stun), 1);
    settle(&mut indexed);
    assert_eq!(
        indexed.state.players[player.index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn fifteen_creatures_are_required_and_untap_as_a_single_exact_payment() {
    let player = Player::P0;
    let fountain = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(fountain, &ARTIFACT)]);
    let mut game = scenario(player);
    game.state.players[player.index()].mana = FIVE_WHITE;
    let source = spawn(&mut game, player, fountain, Zone::Battlefield);
    for _ in 0..24 {
        put(&mut game, player, "Plains", Zone::Battlefield);
    }
    let creatures: Vec<_> = (0..15)
        .map(|_| put(&mut game, player, "Grizzly Bears", Zone::Battlefield))
        .collect();
    for &id in &creatures[..14] {
        game.state.objects[id as usize].tapped = true;
    }
    reject(&mut game, activate(source, 2));
    game.state.objects[creatures[14] as usize].tapped = true;
    act(&mut game, activate(source, 2));
    act(
        &mut game,
        Action::PayCosts {
            payment: FIVE_WHITE,
        },
    );
    for &id in &creatures[..14] {
        let choice = untap(&game, id);
        act(&mut game, choice);
        assert!(game.object_view(id).tapped);
    }
    let final_choice = untap(&game, creatures[14]);
    act(&mut game, final_choice);
    assert!(creatures.iter().all(|&id| !game.object_view(id).tapped));
    assert_eq!(game.outcome(), None);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}
