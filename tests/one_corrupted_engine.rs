//! Corrupted reuses live poison counts in the rules paths that consume them.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const POISON: StatValue = StatValue::OpponentPoisonCounters;
const CORRUPTED: StepGuard = StepGuard::Expression {
    value: POISON,
    minimum: Some(3),
    maximum: None,
};
const CONDITION: StatValue = StatValue::AtLeast {
    value: &POISON,
    minimum: 3,
};
const INFECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddPoison(PlayerSet::Opponent, 1)],
    ),
    ..CardRules::EMPTY
};
const CREATURE_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
        condition: CONDITION,
        keywords: Keywords::DOUBLE_STRIKE,
    }],
}];
const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: CREATURE_GROUP,
    extras: &CardExtras {
        static_ability_groups: CREATURE_GROUP,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: CORRUPTED,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::StatAtLeast {
            value: POISON,
            minimum: 3,
        },
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const BONUS: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 1,
            toughness: 1,
        },
        keywords: Keywords::NONE,
    },
};
const AURA_GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS.bonus.stats)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: CONDITION,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
                keywords: Keywords::FIRST_STRIKE,
            },
        }],
    },
];
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    static_groups: AURA_GROUPS,
    aura: Some(BONUS),
    extras: &CardExtras {
        static_ability_groups: AURA_GROUPS,
        aura: Some(BONUS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FLASHBACK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 1,
        }),
        flashback_condition: Some(CONDITION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: CORRUPTED,
};
const DISCOUNT_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
}];
const DISCOUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::LoseLife(PlayerSet::OpponentPoisonAtLeast(3), 3),
        ],
    ),
    static_groups: DISCOUNT_GROUP,
    extras: &CardExtras {
        cost_reductions: &[REDUCTION],
        static_ability_groups: DISCOUNT_GROUP,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 1,
            },
            Instruction::Counter,
        ],
    ),
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 1,
            },
            Instruction::Exile,
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn poison_opponent(game: &mut Game, player: Player) {
    let shock = put(game, player, "Shock", Zone::Hand);
    cast(game, shock, None);
    settle(game);
    assert_eq!(
        game.observe(player).players[player.other().index()].poison_counters,
        3
    );
}

#[test]
fn corrupted_chooses_the_rules_controller_for_grants_triggers_and_activation() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &INFECT),
        (Card::GrizzlyBears, &CREATURE),
        (named("Pacifism"), &AURA),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.state.players[player.index()].poison_counters = 5;
        game.state.players[opponent.index()].poison_counters = 2;
        let outsider = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let aura = put(&mut game, player, "Pacifism", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(outsider)));
        settle(&mut game);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, bear, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert!(!game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
        assert!(!game.keywords(outsider).contains(Keywords::FIRST_STRIKE));
        assert_eq!(stats(&game, outsider), (4, 4));

        game.state.objects[bear as usize].summoning_sick = false;
        let activate = Action::AnnounceActivate {
            card: bear,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, activate.clone());
        poison_opponent(&mut game, player);
        assert!(game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
        assert!(game.keywords(outsider).contains(Keywords::FIRST_STRIKE));
        assert_eq!(stats(&game, outsider), (5, 4));

        act(&mut game, activate);
        pay(&mut game);
        // Fixture models a threshold change while the activated ability is on the stack.
        game.state.players[opponent.index()].poison_counters = 2;
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert!(!game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
        assert!(!game.keywords(outsider).contains(Keywords::FIRST_STRIKE));
        assert_eq!(stats(&game, outsider), (4, 4));

        poison_opponent(&mut game, player);
        let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, entrant, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let trigger = game.state.stack.last().expect("qualified entry trigger");
        assert!(matches!(trigger.kind, StackKind::TriggeredAbility { .. }));
        let mut below = game.clone();
        below.state.players[opponent.index()].poison_counters = 2;
        settle(&mut game);
        settle(&mut below);
        assert_eq!(game.state.players[player.index()].life, 23);
        assert_eq!(below.state.players[player.index()].life, 21);
    }
}

#[test]
fn corrupted_cost_and_player_selection_check_the_actual_recipient() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &INFECT), (Card::Divination, &DISCOUNT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].poison_counters = 3;
    game.state.players[opponent.index()].poison_counters = 2;
    game.state.players[player.index()].mana = [0, 1, 0, 1, 0, 0];
    let spell = put(&mut game, player, "Divination", Zone::Hand);

    reject(&mut game, Action::AnnounceCast { card: spell });
    poison_opponent(&mut game, player);
    cast(&mut game, spell, None);
    let payment = game.state.stack.last().unwrap().cast.unwrap().payment;
    assert_eq!(payment, [0, 1, 0, 0, 0, 0]);
    let mut below = game.clone();
    below.state.players[opponent.index()].poison_counters = 2;
    settle(&mut game);
    settle(&mut below);
    assert_eq!(game.state.players[opponent.index()].life, 17);
    assert_eq!(below.state.players[opponent.index()].life, 20);
}

#[test]
fn target_controller_threshold_covers_a_creature_and_a_nonopposing_spell() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXILE), (named("Negate"), &COUNTER)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].poison_counters = 3;
    game.state.players[opponent.index()].poison_counters = 2;
    let yours = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let theirs = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    for (target, expected) in [(yours, Zone::Exile), (theirs, Zone::Battlefield)] {
        let exile = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, exile, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, expected);
    }
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let counter = put(&mut game, player, "Negate", Zone::Hand);
    cast(&mut game, spell, None);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    let mut below = game.clone();
    below.state.players[player.index()].poison_counters = 2;
    settle(&mut game);
    settle(&mut below);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(below.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn conditional_flashback_uses_the_owned_graveyard_and_the_normal_payment_transaction() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &INFECT), (Card::Divination, &FLASHBACK)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Divination", Zone::Graveyard);
        let bystander = put(&mut game, opponent, "Divination", Zone::Graveyard);
        let hand = put(&mut game, player, "Divination", Zone::Hand);
        let negate = put(&mut game, opponent, "Negate", Zone::Hand);
        game.state.players[player.index()].poison_counters = 4;
        game.state.players[opponent.index()].poison_counters = 2;
        let flash = Action::AnnounceFlashback { card: spell };
        reject(&mut game, flash.clone());
        cast(&mut game, hand, None);
        settle(&mut game);
        assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, 21);

        poison_opponent(&mut game, player);
        reject(&mut game, Action::AnnounceFlashback { card: bystander });
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == flash)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, flash.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());

        pay(&mut game);
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Flashback
        );
        if game.actor() != Some(opponent) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, negate, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(game.state.players[player.index()].life, 21);

        indexed.restore(&checkpoint).unwrap();
        assert!(indexed.legal_actions().contains(&flash));
        assert_eq!(indexed.object_view(spell).zone, Zone::Graveyard);
        act(&mut indexed, flash);
        pay(&mut indexed);
        settle(&mut indexed);
        assert_eq!(indexed.object_view(spell).zone, Zone::Exile);
        assert_eq!(indexed.state.players[player.index()].life, 22);
    }
}
