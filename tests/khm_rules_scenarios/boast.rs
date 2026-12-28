use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BOAST: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Boast,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::gain_life(3)],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};
const NORMAL: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    ..BOAST
};
const RED: Mana = [0, 0, 0, 1, 0, 0];
const COSTLY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        colored: RED,
        generic: 4,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    ..BOAST
};
const FIGHTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    activated: &[BOAST, BOAST, NORMAL],
    ..CardRules::EMPTY
};
const CHARGED: CardRules = CardRules {
    activated: &[
        COSTLY,
        ActivatedAbility {
            guard: ActivationGuard::Always,
            ..COSTLY
        },
    ],
    ..FIGHTER
};
const RAIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BoastActivatedBy(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
const TWICE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BoastTwiceOnOwnTurn],
    }],
    ..CardRules::EMPTY
};
const REDUCE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BoastReductionPerControlledSubtype(
            "Dragon",
        )],
    }],
    ..CardRules::EMPTY
};
const GIVE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[BOAST],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureActivation(0),
            StaticAbilityFragment::ControlledCreatureActivation(0),
        ],
    }],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const COMBATS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn start(game: &mut Game, action: Action) {
    act(game, action);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn advance(game: &mut Game) {
    match game.state.pending {
        Pending::Priority => act(game, Action::Pass),
        Pending::Attackers => act(game, Action::FinishAttackers),
        Pending::Blockers => act(game, Action::FinishBlockers),
        Pending::Damage => {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        }
        _ => panic!("unexpected combat choice {:?}", game.state.pending),
    }
}

fn declare(game: &mut Game, fighter: CardId) {
    for _ in 0..96 {
        if game.state.pending == Pending::Attackers {
            act(game, Action::Attack { card: fighter });
            act(game, Action::FinishAttackers);
            return;
        }
        advance(game);
    }
    panic!("attacker declaration not reached");
}

fn priority(game: &mut Game, actor: Player) {
    if game.actor() != Some(actor) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(actor));
}

#[test]
fn only_a_paid_boast_fires_the_activators_observer_and_its_copy_cannot_spend_another_use() {
    let p = Player::P1;
    let opt = Card::from_name("Opt").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FIGHTER),
        (observer, &RAIDER),
        (opt, &COPY),
        (Card::Shock, &COUNTER),
    ]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let raider = spawn(&mut game, p, observer, Zone::Battlefield);
    spawn(&mut game, p.other(), observer, Zone::Battlefield);
    let copy = spawn(&mut game, p, opt, Zone::Hand);
    let counter = spawn(&mut game, p, Card::Shock, Zone::Hand);
    reject(&mut game, activation(fighter, 0));
    declare(&mut game, fighter);
    game.state.players[p.index()].mana = [0, 1, 0, 1, 0, 0];
    let checkpoint = game.snapshot();
    let use_first = activation(fighter, 0);
    let view = game.observe(p);
    let slot = view
        .actions
        .iter()
        .position(|action| action == &use_first)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, view.revision, slot).unwrap();
    act(&mut game, use_first.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.state.stack.is_empty());
    assert!(game.observe(p).activation_ordinals.is_empty());
    pay(&mut game);
    pay(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.stack.len(), 2);
    let original = game.state.stack[0].id;
    let trigger = &game.state.stack[1];
    assert_eq!(trigger.source.unwrap().id, raider);
    assert_eq!(trigger.event_player, Some(p));
    let mut countered = game.clone();
    cast(&mut countered, counter, Some(Target::Stack(original)));
    settle(&mut countered);
    assert_eq!(countered.state.players[p.index()].life, 21);
    reject(&mut countered, use_first.clone());
    assert!(countered.legal_actions().contains(&activation(fighter, 1)));
    start(&mut countered, activation(fighter, 2));
    assert_eq!(countered.state.stack.len(), 1);
    settle(&mut countered);
    assert!(countered.legal_actions().contains(&activation(fighter, 2)));
    cast(&mut game, copy, Some(Target::Stack(original)));
    for _ in 0..8 {
        if game.state.stack.iter().any(|item| item.is_copy) {
            break;
        }
        if game.legal_actions().contains(&Action::FinishStackTargets) {
            act(&mut game, Action::FinishStackTargets);
        } else {
            act(&mut game, Action::Pass);
        }
    }
    assert!(game.state.stack.iter().any(|item| item.is_copy));
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 27);
    assert_eq!(game.observe(p).activation_ordinals.len(), 1);
    reject(&mut game, use_first.clone());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, view.revision, slot),
        Err(Error::StaleRevision)
    );
    assert!(indexed.legal_actions().contains(&use_first));
    assert!(indexed.observe(p).activation_ordinals.is_empty());
}

#[test]
fn the_active_players_second_use_is_per_ability_and_multiple_birgi_effects_do_not_add() {
    let p = Player::P0;
    let provider = Card::from_name("Short Bow").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let observer = Card::from_name("Spare Dagger").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &TWICE),
        (Card::GrizzlyBears, &FIGHTER),
        (opt, &STEAL),
        (observer, &RAIDER),
    ]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut game, p, provider, Zone::Battlefield);
    spawn(&mut game, p, provider, Zone::Battlefield);
    spawn(&mut game, p.other(), provider, Zone::Battlefield);
    let observer = spawn(&mut game, p.other(), observer, Zone::Battlefield);
    let steal = spawn(&mut game, p.other(), opt, Zone::Hand);
    declare(&mut game, fighter);
    game.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 0];
    let mut stolen = game.clone();
    start(&mut game, activation(fighter, 0));
    settle(&mut game);
    start(&mut game, activation(fighter, 0));
    settle(&mut game);
    reject(&mut game, activation(fighter, 0));
    start(&mut game, activation(fighter, 1));
    settle(&mut game);
    assert!(game.legal_actions().contains(&activation(fighter, 1)));
    assert_eq!(game.state.players[p.index()].life, 29);

    // The declaration belongs to the creature. The later activator can use
    // an unused ability, but their own-turn permission is currently inactive.
    start(&mut stolen, activation(fighter, 0));
    settle(&mut stolen);
    priority(&mut stolen, p.other());
    cast(&mut stolen, steal, Some(Target::Card(fighter)));
    settle(&mut stolen);
    assert_eq!(stolen.object_view(fighter).controller, p.other());
    priority(&mut stolen, p.other());
    reject(&mut stolen, activation(fighter, 0));
    start(&mut stolen, activation(fighter, 1));
    assert_eq!(
        stolen.state.stack.last().unwrap().source.unwrap().id,
        observer
    );
    assert_eq!(
        stolen.state.stack.last().unwrap().event_player,
        Some(p.other())
    );
    settle(&mut stolen);
    assert_eq!(stolen.state.players[p.other().index()].life, 24);
    priority(&mut stolen, p.other());
    reject(&mut stolen, activation(fighter, 1));
}

#[test]
fn granted_copies_of_one_slot_and_the_bearers_own_ability_have_independent_uses() {
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FIGHTER), (provider, &GIVE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let givers = [
        spawn(&mut game, p, provider, Zone::Battlefield),
        spawn(&mut game, p, provider, Zone::Battlefield),
    ];
    declare(&mut game, fighter);
    let actions = givers.map(|giver| Action::AnnounceCreatureGrant {
        source: game.object_ref(fighter),
        grantor: game.object_ref(giver),
        ability: 0,
    });
    for action in &actions {
        for _ in 0..2 {
            assert_eq!(
                game.legal_actions()
                    .iter()
                    .filter(|candidate| *candidate == action)
                    .count(),
                1
            );
            start(&mut game, action.clone());
            settle(&mut game);
        }
        reject(&mut game, action.clone());
    }
    start(&mut game, activation(fighter, 0));
    settle(&mut game);
    reject(&mut game, activation(fighter, 0));
    assert_eq!(game.state.players[p.index()].life, 35);
}

#[test]
fn dragon_discounts_stack_per_provider_and_per_controlled_dragon_but_cannot_pay_red() {
    let p = Player::P0;
    let reducer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CHARGED), (reducer, &REDUCE)]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    spawn(&mut game, p.other(), reducer, Zone::Battlefield);
    spawn(&mut game, p, reducer, Zone::Battlefield);
    let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
    declare(&mut game, fighter);
    let action = activation(fighter, 0);
    reject(&mut game, action.clone());
    put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    reject(&mut game, action.clone());
    let mut one_reducer = game.clone();
    let forests = [
        put(&mut one_reducer, p, "Forest", Zone::Battlefield),
        put(&mut one_reducer, p, "Forest", Zone::Battlefield),
    ];
    act(&mut one_reducer, action.clone());
    for card in [mountain, forests[0], forests[1]] {
        act(&mut one_reducer, Action::TapMana { card });
    }
    pay(&mut one_reducer);
    settle(&mut one_reducer);
    assert_eq!(one_reducer.state.players[p.index()].mana, [0; 6]);

    spawn(&mut game, p, reducer, Zone::Battlefield);
    reject(&mut game, activation(fighter, 1));
    let mut colorless = game.clone();
    colorless.state.objects[mountain as usize].tapped = true;
    colorless.state.players[p.index()].mana = [0, 0, 0, 0, 0, 10];
    reject(&mut colorless, action.clone());
    act(&mut game, action);
    // The offer includes a currently untapped producer in its funding search.
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|candidate| matches!(candidate, Action::PayCosts { .. }))
    );
    act(&mut game, Action::TapMana { card: mountain });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn declared_attack_history_survives_extra_combat_and_resets_on_the_next_turn() {
    let p = Player::P1;
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FIGHTER), (opt, &COMBATS)]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let extra = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, extra, None);
    settle(&mut game);
    declare(&mut game, fighter);
    start(&mut game, activation(fighter, 0));
    settle(&mut game);
    let turn = game.state.turn;
    declare(&mut game, fighter);
    assert_eq!(game.state.turn, turn);
    reject(&mut game, activation(fighter, 0));
    assert!(game.legal_actions().contains(&activation(fighter, 1)));
    for _ in 0..160 {
        if game.state.turn > turn && game.state.active == p && game.state.step == Step::Main1 {
            break;
        }
        advance(&mut game);
    }
    assert!(game.state.turn > turn);
    reject(&mut game, activation(fighter, 0));
    declare(&mut game, fighter);
    start(&mut game, activation(fighter, 0));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 26);
}

#[test]
fn entering_attacking_or_returning_after_a_blink_does_not_supply_a_boast_declaration() {
    const TOKEN: Card = Card::from_catalogue_id(5243);
    const SUMMON: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensAttacking {
                token: TOKEN,
                amount: AmountValue::Fixed(1),
                tapped: true,
            }],
        }],
        ..FIGHTER
    };
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SUMMON),
        (TOKEN, &FIGHTER),
        (opt, &BLINK),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let declared = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let first = game.object_ref(declared);
    let blink = spawn(&mut game, p, opt, Zone::Hand);
    declare(&mut game, declared);
    for _ in 0..12 {
        if game.state.stack.is_empty() && game.state.resolving.is_none() {
            break;
        }
        if matches!(game.state.pending, Pending::Mobilize { .. }) {
            act(
                &mut game,
                Action::ChooseMobilizeDefender {
                    defender: CombatDefender::Player(p.other()),
                },
            );
        } else {
            act(&mut game, Action::Pass);
        }
    }
    let token = game
        .state
        .attackers
        .iter()
        .find(|attacker| attacker.card != declared)
        .unwrap()
        .card;
    assert_eq!(game.object_view(token).card, TOKEN);
    reject(&mut game, activation(token, 0));
    assert!(game.legal_actions().contains(&activation(declared, 0)));
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut game, blink, Some(Target::Card(declared)));
    settle(&mut game);
    assert_ne!(first, game.object_ref(declared));
    assert_eq!(game.object_view(declared).zone, Zone::Battlefield);
    reject(&mut game, activation(declared, 0));
}

#[test]
fn an_attacking_only_activation_ends_with_combat() {
    const ONLY_ATTACKING: ActivatedAbility = ActivatedAbility {
        guard: ActivationGuard::SourceCurrentlyAttacking,
        ..BOAST
    };
    const CARD_RULES: CardRules = CardRules {
        activated: &[ONLY_ATTACKING],
        ..FIGHTER
    };
    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &CARD_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Battlefield);
    let action = activation(source, 0);
    reject(&mut game, action.clone());
    declare(&mut game, source);

    assert!(game.legal_actions().contains(&action));
    start(&mut game, action.clone());
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    for _ in 0..32 {
        if game.state.step == Step::Main2 && game.state.pending == Pending::Priority {
            break;
        }
        advance(&mut game);
    }
    assert_eq!(game.state.step, Step::Main2);
    assert!(!game.legal_actions().contains(&action));
    reject(&mut game, action);
}

#[test]
fn fixed_turn_limits_count_paid_activations_even_if_countered_or_under_new_control() {
    const LIMITED: CardRules = CardRules {
        activated: &[NORMAL, NORMAL],
        extras: &CardExtras {
            activation_turn_limits: &[(0, 2), (1, 3)],
            ..CardExtras::EMPTY
        },
        ..FIGHTER
    };
    let p = Player::P0;
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIMITED),
        (Card::Shock, &COUNTER),
        (opt, &STEAL),
    ]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let counter = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let steal = spawn(&mut game, p.other(), opt, Zone::Hand);
    game.state.players[p.index()].mana = RED;
    game.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 0];
    let use_first = activation(fighter, 0);
    act(&mut game, use_first.clone());
    assert!(game.observe(p).activation_ordinals.is_empty());
    pay(&mut game);
    let original = game.state.stack[0].id;
    cast(&mut game, counter, Some(Target::Stack(original)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    start(&mut game, use_first.clone());
    reject(&mut game, use_first.clone());
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    priority(&mut game, p.other());
    cast(&mut game, steal, Some(Target::Card(fighter)));
    settle(&mut game);
    priority(&mut game, p.other());
    reject(&mut game, use_first.clone());
    for _ in 0..3 {
        start(&mut game, activation(fighter, 1));
    }
    reject(&mut game, activation(fighter, 1));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 29);
    let turn = game.state.turn;
    for _ in 0..96 {
        if game.state.turn > turn && game.state.pending == Pending::Priority {
            break;
        }
        advance(&mut game);
    }
    assert!(game.state.turn > turn);
    assert!(game.observe(p).activation_ordinals.is_empty());
    priority(&mut game, p);
    start(&mut game, use_first);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 26);
}

#[test]
fn fixed_turn_limits_are_independent_for_identical_static_grants() {
    const GRANTS: CardRules = CardRules {
        activated: &[NORMAL],
        extras: &CardExtras {
            activation_turn_limits: &[(0, 2)],
            ..CardExtras::EMPTY
        },
        ..GIVE
    };
    let p = Player::P1;
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &GRANTS)]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let giver = spawn(&mut game, p, provider, Zone::Battlefield);
    let action = Action::AnnounceCreatureGrant {
        source: game.object_ref(fighter),
        grantor: game.object_ref(giver),
        ability: 0,
    };
    for _ in 0..4 {
        start(&mut game, action.clone());
        settle(&mut game);
    }
    reject(&mut game, action);
    assert_eq!(game.state.players[p.index()].life, 32);
    let uses = game.observe(p).activation_ordinals;
    assert_eq!(
        uses.iter().map(|row| row.ordinal).collect::<Vec<_>>(),
        [1, 2, 1, 2]
    );
    assert_ne!(uses[0].boast_grant, uses[2].boast_grant);
}

#[test]
fn fixed_turn_limits_include_immediate_mana_and_survive_indexed_replay() {
    const LIMITED: CardRules = CardRules {
        activated: &[ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed(RED))],
            ..NORMAL
        }],
        extras: &CardExtras {
            activation_turn_limits: &[(0, 3)],
            ..CardExtras::EMPTY
        },
        ..FIGHTER
    };
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LIMITED)]);
    let mut game = scenario(p);
    let fighter = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    game.state.players[p.index()].mana = [0; 6];
    let action = Action::ActivateMana {
        card: fighter,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: RED,
    };
    let announce = Action::AnnounceMana {
        card: fighter,
        ability: 0,
        counter_payment: Counters::default(),
        production: RED,
    };
    act(&mut game, action.clone());
    start(&mut game, announce.clone());
    let checkpoint = game.snapshot();
    let view = game.observe(p);
    let slot = view.actions.iter().position(|a| a == &action).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, view.revision, slot).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
    assert_eq!(game.observe(p).activation_ordinals.len(), 3);
    reject(&mut game, action.clone());
    reject(&mut game, announce);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, view.revision, slot),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    game.move_object(fighter, Zone::Exile);
    game.move_object(fighter, Zone::Battlefield);
    act(&mut game, action);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 4, 0, 0]);
    assert_eq!(
        game.observe(p).activation_ordinals.last().unwrap().ordinal,
        1
    );
}
