//! Historical payment and casting facts used by typed resolution programs.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const IN_MAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn actual_cast_main_phase_fact_does_not_carry_into_a_spell_copy() {
    let opt = Card::from_name("Opt").unwrap();
    let copying = Card::from_name("Giant Growth").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &IN_MAIN), (copying, &COPY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let original = spawn(&mut game, player, opt, Zone::Hand);
        let copier = spawn(&mut game, player, copying, Zone::Hand);
        let mut off_turn = game.clone();
        off_turn.state.active = player.other();
        cast(&mut off_turn, original, None);
        settle(&mut off_turn);
        assert_eq!(off_turn.state.players[player.index()].life, 20);

        cast(&mut game, original, None);
        cast(&mut game, copier, Some(Target::Spell(original)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.state.stack.last().unwrap().is_copy);
        game.state.step = Step::End;
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

const LOOT: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::Draw(PlayerSet::Controller, 1),
        Instruction::DiscardRememberKinds(PlayerSet::Controller, 1),
        Instruction::IfDiscardedKinds {
            kinds: 4 | 8,
            skip: 2,
        },
        Instruction::LoseLife(PlayerSet::Opponent, 1),
        Instruction::GainLife(PlayerSet::Controller, 1),
    ],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const LOOT_AND_GRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        LOOT,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 4 | 8,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
            sorcery: true,
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};

fn announce(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn selected_discard_and_exact_paid_graveyard_route_have_separate_receipts() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOOT_AND_GRANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let sorcery = put(&mut game, player, "Divination", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let other = put(&mut game, player, "Divination", Zone::Graveyard);
    announce(&mut game, source, 0);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut discarded_land = game.clone();
    act(&mut discarded_land, Action::Discard { card: land });
    assert_eq!(discarded_land.state.players[player.index()].life, 20);
    act(&mut game, Action::Discard { card: sorcery });
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 19);

    announce(&mut game, source, 1);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(sorcery),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let permitted = |action: &Action, card| matches!(action, Action::AnnounceGraveyardPaid { object, .. } if object.card == card);
    assert!(!game.legal_actions().iter().any(|a| permitted(a, other)));
    let mut stale = game.clone();
    stale.move_object(sorcery, Zone::Exile);
    stale.move_object(sorcery, Zone::Graveyard);
    assert!(!stale.legal_actions().iter().any(|a| permitted(a, sorcery)));
    choose(&mut game, |action| permitted(action, sorcery));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(sorcery).zone, Zone::Exile);
}

const REPEATED: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::IfActivationOrdinalAtLeast {
                minimum: 4,
                skip: 1,
            },
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
        ..LOOT
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    ..CardRules::EMPTY
};

#[test]
fn fourth_and_fifth_payments_schedule_separate_exact_end_step_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &REPEATED)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..5 {
        announce(&mut game, source, 0);
        pay(&mut game);
    }
    let ordinals: Vec<_> = game
        .observe(player)
        .activation_ordinals
        .into_iter()
        .map(|row| row.ordinal)
        .collect();
    assert_eq!(ordinals, [1, 2, 3, 4, 5]);
    settle(&mut game);
    let mut reentered = game.clone();
    reentered.move_object(source, Zone::Exile);
    reentered.move_object(source, Zone::Battlefield);
    for branch in [&mut game, &mut reentered] {
        branch.begin_step(Step::End);
        branch.give_priority();
        branch.prepare_triggers();
        while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
            choose(branch, |a| matches!(a, Action::PutTrigger { .. }));
        }
        assert_eq!(branch.state.stack.len(), 2);
        settle(branch);
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(reentered.object_view(source).zone, Zone::Battlefield);
}

const REVEAL_TABLET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 5,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCountShortfall(1),
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn public_reveal_moves_a_land_or_draws_only_after_bottoming_the_cohort() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL_TABLET)]);
    let player = Player::P0;
    for hit in [false, true] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        for _ in 0..4 {
            put(&mut game, player, "Opt", Zone::Library);
        }
        let top = put(
            &mut game,
            player,
            if hit { "Mountain" } else { "Opt" },
            Zone::Library,
        );
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let view = game.observe(player.other()).library_selection.unwrap();
        assert!(view.public);
        assert_eq!(view.remaining.len(), 5);
        if hit {
            act(&mut game, Action::SelectLibrary { card: top });
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        if hit {
            assert_eq!(game.object_view(top).zone, Zone::Hand);
            assert!(
                game.observe(player.other())
                    .known_hand
                    .contains(&game.object_ref(top))
            );
        }
        assert_eq!(game.observe(player.other()).zone_reveals.len(), 5);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(!hit)
        );
    }
}

#[test]
fn public_reveal_forgets_randomized_positions_but_keeps_singleton_knowledge() {
    use rustmage_core::rng::Rng;

    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL_TABLET)]);
    let player = Player::P0;
    let opponent = player.other();
    let short_library = |names: &[&str]| {
        let mut game = scenario(player);
        while let Some(card) = game.top_library_card(player) {
            game.move_object(card, Zone::Graveyard);
        }
        let cards: Vec<_> = names
            .iter()
            .map(|name| put(&mut game, player, name, Zone::Library))
            .collect();
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        (game, cards)
    };

    let (game, cards) = short_library(&["Shock", "Opt"]);
    let seen = game.observe(opponent).known_library_top[player.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (
            RevealedLibraryCard::FACE_ONLY,
            game.object_view(cards[1]).card
        )
    );
    for (seed, draw_index) in [(0, 1), (2, 0)] {
        let mut branch = game.clone();
        branch.state.rng = Rng(seed);
        act(&mut branch, Action::FinishLibrarySelection);
        assert_eq!(branch.object_view(cards[draw_index]).zone, Zone::Hand);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            1
        );
        let view = branch.observe(opponent);
        assert!(view.known_hand.is_empty());
        assert!(view.known_library_top[player.index()].is_none());
    }

    let (mut one_nonland, cards) = short_library(&["Opt"]);
    act(&mut one_nonland, Action::FinishLibrarySelection);
    assert_eq!(one_nonland.object_view(cards[0]).zone, Zone::Hand);
    assert!(
        one_nonland
            .observe(opponent)
            .known_hand
            .contains(&one_nonland.object_ref(cards[0]))
    );

    for names in [&["Mountain"][..], &["Mountain", "Opt"][..]] {
        let (mut game, cards) = short_library(names);
        act(&mut game, Action::SelectLibrary { card: cards[0] });
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.object_view(cards[0]).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        let still_top = cards
            .get(1)
            .map(|&card| (RevealedLibraryCard::FACE_ONLY, game.object_view(card).card));
        assert_eq!(
            game.observe(opponent).known_library_top[player.index()]
                .map(|card| (card.object, card.card)),
            still_top
        );
    }
}
