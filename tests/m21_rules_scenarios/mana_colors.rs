use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

const ABILITY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};

const FLEXIBILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::SpendManaAsAnyColor],
}];

const ORRERY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: FLEXIBILITY,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 5,
        ]))],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};

const RESTRICTED_PRODUCER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 2]),
            quality: &ManaQuality {
                restriction: ManaRestriction::InstantSorcery,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};

const RETIRING_PROVIDER: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        ..ORRERY.activated[0]
    }],
    ..ORRERY
};

const CHARGED_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 1],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: BLUE,
                generic: u32::MAX,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};

const INSTANT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};

const REPEATED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayRepeatedManaReflexive {
                ability: 1,
                unit: ManaCost {
                    colored: BLUE,
                    generic: 1,
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn cast_funding_recolors_mana_without_changing_its_purpose_or_receipt() {
    let provider = Card::from_name("Skyclave Relic").unwrap();
    let restricted = Card::from_name("Honored Heirloom").unwrap();
    let instant = Card::from_name("Lightning Helix").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &ORRERY),
        (restricted, &RESTRICTED_PRODUCER),
        (instant, &INSTANT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, instant, Zone::Hand);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let producer = spawn(&mut game, player, restricted, Zone::Battlefield);
    let creature = put(&mut game, player, "Cunning Coyote", Zone::Hand);
    let announce = Action::AnnounceCast { card };
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, announce.clone());

    let own_provider = spawn(&mut game, player, provider, Zone::Battlefield);
    game.state.objects[own_provider as usize].tapped = true;
    reject(&mut game, Action::AnnounceCast { card: creature });
    act(&mut game, announce);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == producer),
    );
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0; 6]);
    assert_eq!(domain.generic_total(), 2);
    assert!(domain.contains([0, 0, 0, 0, 0, 2]));
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.payment, [0, 0, 0, 0, 0, 2]);
}

#[test]
fn funding_rechecks_whether_sacrificing_the_provider_removes_the_permission() {
    let provider = Card::from_name("Skyclave Relic").unwrap();
    let instant = Card::from_name("Lightning Helix").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &RETIRING_PROVIDER), (instant, &INSTANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let card = spawn(&mut game, player, instant, Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card });
}

#[test]
fn activation_preserves_colorless_symbols_and_handles_wide_substitution() {
    let provider = Card::from_name("Skyclave Relic").unwrap();
    let artifact = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ORRERY), (artifact, &CHARGED_ARTIFACT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    game.state.objects[source as usize].tapped = true;
    let card = spawn(&mut game, player, artifact, Zone::Battlefield);

    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 0];
    let activate = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    game.state.players[player.index()].mana = std::array::from_fn(|i| RED[i] + COLORLESS[i]);
    act(&mut game, activate);
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, COLORLESS);
    assert_eq!(domain.generic_total(), 1);
    pay(&mut game);
    settle(&mut game);

    game.state.players[player.index()].mana = [0, 0, 0, u32::MAX, 0, 1];
    act(
        &mut game,
        Action::AnnounceActivate {
            card,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.generic_total(), u64::from(u32::MAX) + 1);
    assert!(domain.contains([0, 0, 0, u32::MAX, 0, 1]));
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn repeatable_resolution_cost_uses_live_spend_permission_and_exact_payment() {
    let provider = Card::from_name("Skyclave Relic").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ORRERY), (Card::HillGiant, &REPEATED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    game.state.objects[source as usize].tapped = true;
    let creature = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    cast(&mut game, creature, None);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }

    assert_eq!(game.x_choice().unwrap().intervals[0].maximum, 2);
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    let pay = Action::PayResolutionMana {
        payment: [0, 0, 0, 0, 0, 4],
    };
    let mut lost_provider = game.clone();
    lost_provider.move_object(source, Zone::Graveyard);
    reject(&mut lost_provider, pay.clone());

    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &pay)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, pay.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, pay);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].mana, COLORLESS);
}
