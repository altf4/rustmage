//! Amonkhet damage and counter replacement rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;

const MAGE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_TO_COUNTERS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DAMAGE_TO_COUNTERS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const INSULT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::DoubleControlledDamageThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_creature_gets_counters_instead_of_lifelink_deathtouch_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let spell = put(&mut game, player, "Bite Down", Zone::Hand);

    let life = game.observe(player).players[player.index()].life;
    announce(
        &mut game,
        spell,
        &[Target::Card(dealer), Target::Card(recipient)],
    );
    settle(&mut game);

    assert_eq!(
        game.counter_count(recipient, CounterKind::MinusOne),
        2,
        "noncombat damage to the opposing creature must become counters"
    );
    assert_eq!(game.object_view(recipient).zone, Zone::Battlefield);
    assert_eq!(game.object_view(recipient).damage, 0);
    assert_eq!(game.observe(player).players[player.index()].life, life);
}

#[test]
fn resolved_damage_doublers_stack_for_their_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Divination").unwrap(), &INSULT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    for _ in 0..2 {
        let effect = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, effect, None);
        settle(&mut game);
        assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
    }

    let life = game.observe(opponent).players[opponent.index()].life;
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    for _ in 0..2 {
        act(&mut game, Action::Pass);
    }
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseResolvedDamageReplacement { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(
        game.observe(opponent).players[opponent.index()].life,
        life - 8,
        "each resolved effect doubles the controlled spell's damage once"
    );
}

#[test]
fn prevented_damage_and_prohibited_counters_do_not_create_damage_or_counter_receipts() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mage = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    game.add_counter(recipient, CounterKind::Shield, 1);
    let shield = game.object_ref(recipient);
    let replace = Action::ChooseReplacement {
        source: game.object_ref(mage),
        ability: 0,
    };
    let prevent = Action::ChooseDamagePrevention {
        source: shield,
        prevention: DamagePreventionKind::ShieldCounter,
    };
    let mut prohibited = game.clone();
    put(&mut prohibited, opponent, "Solemnity", Zone::Battlefield);

    for (mut branch, choice, minus, shields) in [
        (game.clone(), prevent, 0, 0),
        (game, replace.clone(), 2, 1),
        (prohibited, replace, 0, 1),
    ] {
        let shock = put(&mut branch, player, "Shock", Zone::Hand);
        cast(&mut branch, shock, Some(Target::Card(recipient)));
        act(&mut branch, Action::Pass);
        act(&mut branch, Action::Pass);
        assert_eq!(branch.actor(), Some(opponent));
        act(&mut branch, choice);
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(recipient, CounterKind::MinusOne),
            minus
        );
        assert_eq!(
            branch.counter_count(recipient, CounterKind::Shield),
            shields
        );
        assert_eq!(branch.object_view(recipient).damage, 0);
    }
}

#[test]
fn opposing_fight_spell_uses_each_dealers_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let mage_controller = Player::P1;
    let opponent = mage_controller.other();
    let mut game = scenario(opponent);
    put(
        &mut game,
        mage_controller,
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let dealer = put(
        &mut game,
        mage_controller,
        "Vampire Nighthawk",
        Zone::Battlefield,
    );
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let fight = put(&mut game, opponent, "Prey Upon", Zone::Hand);
    announce(
        &mut game,
        fight,
        &[Target::Card(recipient), Target::Card(dealer)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 2);
    assert_eq!(game.object_view(recipient).damage, 0);
}

#[test]
fn sacrificed_stolen_source_retains_its_last_controller_for_damage_replacement() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let fanatic = put(&mut game, opponent, "Mogg Fanatic", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let theft = put(&mut game, player, "Act of Treason", Zone::Hand);
    cast(&mut game, theft, Some(Target::Card(fanatic)));
    settle(&mut game);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: fanatic,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(fanatic).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 1);
    assert_eq!(game.object_view(recipient).damage, 0);
}

#[test]
fn damage_batch_commits_all_actual_counter_placements_together() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::CounterBatchPlacedByYou {
                kind: CounterKind::MinusOne,
                filter: CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MAGE),
        (Card::from_name("Short Bow").unwrap(), &WATCHER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    // A wide board shares one counter-placement event. The mage remains
    // present until the entire damage batch is complete.
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, opponent, "Doubling Season", Zone::Battlefield);
    let ally = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    let recipients: Vec<_> = (0..32)
        .map(|_| put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield))
        .collect();
    let pyroclasm = put(&mut game, player, "Pyroclasm", Zone::Hand);
    cast(&mut game, pyroclasm, None);
    settle(&mut game);

    for recipient in recipients {
        assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 4);
        assert_eq!(game.object_view(recipient).damage, 0);
    }
    assert_eq!(game.counter_count(ally, CounterKind::MinusOne), 0);
    assert_eq!(game.object_view(ally).damage, 2);
    assert_eq!(
        game.observe(player).players[player.index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn damage_doubler_uses_dealer_control_and_expires_with_unpreventability() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Divination").unwrap(), &INSULT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    cast(&mut game, spell, None);
    let spell_source = game.state.stack.last().unwrap().source.unwrap().object;
    settle(&mut game);
    let view = game.observe(opponent);
    assert!(view.damage_prevention_prohibited);
    assert_eq!(view.controlled_damage_doublers.len(), 1);
    assert_eq!(view.controlled_damage_doublers[0].source, spell_source);
    assert_eq!(view.controlled_damage_doublers[0].controller, player);

    game.add_counter(recipient, CounterKind::Shield, 1);
    let hit = |game: &Game, dealer, target, combat| DamageEvent {
        preventable: true,
        source: game.damage_source(dealer),
        target,
        amount: 2,
        combat,
    };
    game.apply_damage_batch(&[
        hit(&game, ally, Target::Player(opponent), true),
        hit(&game, enemy, Target::Player(player), false),
        hit(&game, enemy, Target::Card(recipient), false),
    ]);
    game.advance_replacements(true);
    assert_eq!(game.observe(player).players[player.index()].life, 18);
    assert_eq!(game.observe(opponent).players[opponent.index()].life, 16);
    assert_eq!(game.object_view(recipient).damage, 2);
    assert_eq!(game.counter_count(recipient, CounterKind::Shield), 0);

    let turn = game.state.turn;
    for _ in 0..32 {
        if game.state.turn != turn {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(game.state.turn, turn);
    let view = game.observe(player);
    assert!(!view.damage_prevention_prohibited);
    assert!(view.controlled_damage_doublers.is_empty());

    game.add_counter(recipient, CounterKind::Shield, 1);
    game.apply_damage_batch(&[
        hit(&game, ally, Target::Player(opponent), false),
        hit(&game, enemy, Target::Card(recipient), false),
    ]);
    game.advance_replacements(true);
    assert_eq!(game.observe(opponent).players[opponent.index()].life, 14);
    assert_eq!(game.object_view(recipient).damage, 0);
    assert_eq!(game.counter_count(recipient, CounterKind::Shield), 0);
}

#[test]
fn damage_doubler_and_conversion_can_be_ordered_by_the_affected_player() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MAGE),
        (Card::from_name("Divination").unwrap(), &INSULT),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mage = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(recipient)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.actor(), Some(opponent));
    let menu = game.observe(opponent).replacement_choice.unwrap();
    assert_eq!(menu.damage.unwrap().amount, 2);
    let double = Action::ChooseResolvedDamageReplacement {
        effect: menu.controlled_damage_doublers[0].id,
    };
    let position = game
        .legal_actions()
        .iter()
        .position(|action| *action == double)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), position)
        .unwrap();
    act(&mut game, double);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.counter_count(recipient, CounterKind::MinusOne), 4);
    assert_eq!(game.object_view(recipient).damage, 0);

    indexed.restore(&saved).unwrap();
    let source = indexed.object_ref(mage);
    act(
        &mut indexed,
        Action::ChooseReplacement { source, ability: 0 },
    );
    assert_eq!(indexed.counter_count(recipient, CounterKind::MinusOne), 2);
    assert_eq!(indexed.object_view(recipient).damage, 0);
}

const VIZIER_REPLACEMENT: ReplacementSpec =
    ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement;

macro_rules! replacement_fixture {
    ($effect:expr, $fragments:expr, $extras:expr $(,)?) => {
        CardRules {
            effect: $effect,
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: $fragments,
            }],
            extras: $extras,
            ..CardRules::EMPTY
        }
    };
}

const VIZIER: CardRules = replacement_fixture!(
    Effect::Creature(2, 1),
    &[StaticAbilityFragment::Replacement(0, VIZIER_REPLACEMENT)],
    &CardExtras {
        replacement_effects: &[VIZIER_REPLACEMENT],
        ..CardExtras::EMPTY
    },
);

const HEKMA_REPLACEMENT: ReplacementSpec = ReplacementSpec::PreventOpposingDamageToController(1);
const HEKMA: CardRules = replacement_fixture!(
    Effect::Permanent,
    &[StaticAbilityFragment::Replacement(0, HEKMA_REPLACEMENT)],
    &CardExtras {
        replacement_effects: &[HEKMA_REPLACEMENT],
        ..CardExtras::EMPTY
    },
);

const INTERVENTION_REPLACEMENT: ReplacementSpec =
    ReplacementSpec::PreventChosenNameDamageToControllerOrPermanent;
const INTERVENTION: CardRules = replacement_fixture!(
    Effect::Permanent,
    &[StaticAbilityFragment::Replacement(
        0,
        INTERVENTION_REPLACEMENT
    )],
    &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandCardName),
        replacement_effects: &[INTERVENTION_REPLACEMENT],
        ..CardExtras::EMPTY
    },
);

const GIDEON_EMBLEM: CardRules = replacement_fixture!(
    Effect::Emblem,
    &[
        StaticAbilityFragment::EmblemCantLoseGameAndOpponentsCantWinWhileControlsPlaneswalkerSubtype(
            "Gideon",
        ),
    ],
    &CardExtras::EMPTY,
);

fn deal_test_damage(
    game: &mut Game,
    source: CardId,
    recipient: Target,
    amount: i128,
    preventable: bool,
) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target: recipient,
        amount,
        preventable,
        combat: false,
    }]);
    game.advance_replacements(true);
}

#[test]
fn vizier_reduces_negative_creature_entry_counters() {
    const ENTERS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        enters: InitialCounters {
            minus_one: 1,
            plus_one: 0,
            loyalty: 0,
            stun: 0,
            lore: 0,
        },
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &VIZIER), (Card::HillGiant, &ENTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, entrant, None);
    settle(&mut game);
    assert_eq!(game.counter_count(entrant, CounterKind::MinusOne), 0);
}

#[test]
fn hekma_prevents_one_damage_only_to_its_controller_from_an_opponent() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Solemnity").unwrap(), &HEKMA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Solemnity", Zone::Battlefield);
    let dealer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    deal_test_damage(&mut game, dealer, Target::Player(player), 3, true);
    assert_eq!(game.observe(player).players[player.index()].life, 18);
}

#[test]
fn intervention_prevents_damage_from_its_chosen_name_to_its_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Solemnity").unwrap(), &INTERVENTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Solemnity", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(rustmage::CardName::from_name("Shock").unwrap()),
        },
    );
    settle(&mut game);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.observe(player).players[player.index()].life, 20);
}

#[test]
fn targeted_permanent_prevention_blocks_outgoing_damage() {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[Instruction::PreventDamageFromTargetsUntilNextTurn],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SHIELD)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let dealer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(dealer)));
    settle(&mut game);
    deal_test_damage(&mut game, dealer, Target::Player(player), 3, true);
    assert_eq!(game.observe(player).players[player.index()].life, 20);

    let other_source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    deal_test_damage(&mut game, other_source, Target::Card(dealer), 2, true);
    assert_eq!(game.object_view(dealer).damage, 2);

    for active in [player.other(), player] {
        let turn = game.state.turn;
        for _ in 0..32 {
            if game.state.turn != turn {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
        assert_eq!(game.state.active, active);
        assert_ne!(game.state.turn, turn);
        deal_test_damage(&mut game, dealer, Target::Player(player), 3, true);
        assert_eq!(
            game.observe(player).players[player.index()].life,
            if active == player { 17 } else { 20 }
        );
    }
}

#[test]
fn gideon_emblem_checks_live_control_for_loss_and_opponent_win() {
    let factory = Card::from_catalogue_id(11163);
    let _rules = fixture_rules::activate(&[(factory, &GIDEON_EMBLEM)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let gideon = put(
        &mut game,
        player,
        "Gideon, the Oathsworn",
        Zone::Battlefield,
    );
    let other_gideon = put(
        &mut game,
        opponent,
        "Gideon, the Oathsworn",
        Zone::Battlefield,
    );
    game.add_counter(gideon, CounterKind::Loyalty, 4);
    game.add_counter(other_gideon, CounterKind::Loyalty, 4);
    game.create_emblem(player, factory);
    game.state.players[player.index()].life = 0;
    assert_eq!(game.state_based_game_losses(), [false, false]);
    game.try_win_game(opponent);
    assert!(game.outcome().is_none());

    game.state.players[player.index()].life = 20;
    let remove = put(&mut game, player, "Hero's Downfall", Zone::Hand);
    cast(&mut game, remove, Some(Target::Card(gideon)));
    settle(&mut game);
    assert_eq!(game.object_view(gideon).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other_gideon).zone, Zone::Battlefield);
    game.state.players[player.index()].life = 0;
    assert_eq!(game.state_based_game_losses(), [true, false]);
    game.try_win_game(opponent);
    assert_eq!(game.outcome(), Some(Outcome::Winner(opponent)));
}

#[test]
fn vizier_counter_order_changes_entry_result_and_restores_the_pending_entrant() {
    const ENTERS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        enters: InitialCounters {
            minus_one: 1,
            plus_one: 0,
            loyalty: 0,
            stun: 0,
            lore: 0,
        },
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &VIZIER), (Card::HillGiant, &ENTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let vizier = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let reduce = Action::ChooseReplacement {
        source: game.object_ref(vizier),
        ability: 0,
    };
    let double = Action::ChooseReplacement {
        source: game.object_ref(doubler),
        ability: 1,
    };
    let menu = game.observe(player).replacement_choice.unwrap();
    assert_eq!(menu.object.unwrap().card, entrant);
    assert_eq!(menu.counters.unwrap().minus_one, 1);
    let position = game
        .legal_actions()
        .iter()
        .position(|action| *action == double)
        .unwrap();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, game.revision(), position)
        .unwrap();
    act(&mut game, double);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(entrant, CounterKind::MinusOne), 1);
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, reduce);
    assert_eq!(indexed.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(indexed.counter_count(entrant, CounterKind::MinusOne), 0);
}

#[test]
fn entering_vizier_cannot_replace_sibling_counters_in_the_same_batch() {
    const ENTERS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        enters: InitialCounters {
            minus_one: 1,
            plus_one: 0,
            loyalty: 0,
            stun: 0,
            lore: 0,
        },
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &VIZIER), (Card::HillGiant, &ENTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let vizier = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let raise = put(&mut game, player, "Rise of the Dark Realms", Zone::Hand);
    cast(&mut game, raise, None);
    settle(&mut game);
    assert_eq!(game.object_view(vizier).zone, Zone::Battlefield);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(entrant, CounterKind::MinusOne), 1);
}

#[test]
fn vizier_allows_paid_blight_when_the_cost_placement_is_reduced_to_zero() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &VIZIER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let slinger = put(&mut game, player, "Sting-Slinger", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let witness = game.object_ref(slinger);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: slinger,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for _ in 0..8 {
        if game.state.announcing.is_none() {
            break;
        }
        match game.state.pending {
            Pending::CastCosts { .. } => {
                let row = game
                    .state
                    .announcing
                    .as_ref()
                    .unwrap()
                    .cast_costs
                    .as_ref()
                    .unwrap()
                    .clauses
                    .iter()
                    .position(|row| !row.paid)
                    .unwrap();
                act(&mut game, Action::ChooseCastCost { clause: row as u16 });
            }
            Pending::AdditionalCost { .. } => {
                act(&mut game, Action::ChooseAdditionalCost { object: witness });
            }
            Pending::PayCosts { .. } => {
                if game.legal_actions().contains(&Action::BeginOrderedCosts) {
                    act(&mut game, Action::BeginOrderedCosts);
                } else {
                    pay(&mut game);
                }
            }
            ref pending => panic!("unexpected paid blight action {pending:?}"),
        }
    }
    assert!(game.state.announcing.is_none());
    assert!(game.object_view(slinger).tapped);
    assert_eq!(game.counter_count(slinger, CounterKind::MinusOne), 0);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(
        game.observe(player).players[player.other().index()].life,
        18
    );
}

#[test]
fn hekma_respects_recipient_controller_and_unpreventable_damage() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Solemnity").unwrap(), &HEKMA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Solemnity", Zone::Battlefield);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    deal_test_damage(&mut game, ally, Target::Player(player), 2, true);
    deal_test_damage(&mut game, enemy, Target::Card(ally), 2, true);
    deal_test_damage(&mut game, enemy, Target::Player(player), 2, false);
    assert_eq!(game.observe(player).players[player.index()].life, 16);
    assert_eq!(game.object_view(ally).damage, 2);
}

#[test]
fn intervention_matches_last_known_damager_name_and_only_current_own_permanents() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Solemnity").unwrap(), &INTERVENTION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let effect = put(&mut game, player, "Solemnity", Zone::Hand);
    cast(&mut game, effect, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(
                rustmage::CardName::from_name("Mogg Fanatic").unwrap(),
            ),
        },
    );
    settle(&mut game);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    for (target, expected_damage) in [(ally, 0), (enemy, 1)] {
        let source = put(&mut game, player, "Mogg Fanatic", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(target).damage, expected_damage);
    }
}
