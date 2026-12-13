use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SNOW_FOREST: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ICE_KEEPER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        snow: true,
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(CounterKind::Ice),
        ),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastOpponentsIceExileWithSnowMana],
    }],
    ..CardRules::EMPTY
};

#[test]
fn ice_marks_only_the_countered_exile_branch_of_an_opposing_nontoken_death() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ICE_KEEPER)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let keeper = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    put(&mut game, actor, "Rest in Peace", Zone::Battlefield);
    let stolen = put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), actor.other(), None);
    let original = game.object_ref(stolen);
    let shock = put(&mut game, actor, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(stolen)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let with_ice = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::ExileWithCounter {
            source: game.object_ref(keeper),
            counter: CounterKind::Ice,
        },
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == with_ice)
        .unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor.other(), revision, index).unwrap();
    act(&mut game, with_ice);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let exile = game.object_ref(stolen);
    assert_ne!(original, exile);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.counter_count(stolen, CounterKind::Ice), 1);
    reject(&mut game, Action::AnnounceExile { card: stolen });

    indexed.restore(&saved).unwrap();
    act(
        &mut indexed,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    settle(&mut indexed);
    assert_eq!(indexed.object_view(stolen).zone, Zone::Exile);
    assert_eq!(indexed.counter_count(stolen, CounterKind::Ice), 0);
    game.move_object(stolen, Zone::Hand);
    game.move_object(stolen, Zone::Exile);
    assert_ne!(game.object_ref(stolen), exile);
    assert_eq!(game.counter_count(stolen, CounterKind::Ice), 0);
}

#[test]
fn casting_an_ice_marked_spell_spends_only_snow_units_as_other_colors() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &ICE_KEEPER), (Card::Island, &SNOW_FOREST)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let keeper = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let card = put(&mut game, actor.other(), "Grizzly Bears", Zone::Exile);
    let hand = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
    game.add_counter(card, CounterKind::Ice, 1);
    let colored = [0, 2, 0, 0, 0, 0];
    game.state.players[actor.index()].mana = colored;
    let announce = Action::AnnounceExile { card };
    reject(&mut game, announce.clone());
    let snow = put(&mut game, actor, "Island", Zone::Battlefield);
    assert!(game.legal_actions().contains(&announce));
    reject(&mut game, Action::AnnounceCast { card: hand });
    let mut departed = game.clone();
    assert!(departed.move_object(keeper, Zone::Graveyard).moved);
    reject(&mut departed, announce.clone());

    act(&mut game, announce);
    act(&mut game, Action::TapMana { card: snow });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.snow_as_any_color, Some([0, 1, 0, 0, 0, 0]));
    assert!(!domain.contains([0, 1, 0, 0, 0, 0]));
    assert!(domain.contains(colored));
    let pay = Action::PayCosts { payment: colored };
    let index = game.legal_actions().iter().position(|a| *a == pay).unwrap();
    let revision = game.revision();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, pay.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, pay);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let event = game
        .state
        .stack
        .last()
        .unwrap()
        .actual_cast_event()
        .unwrap();
    assert_eq!(event.snow_mana_spent, 1);
    assert_eq!(event.snow_colors, 1 << 1);
    assert_eq!(event.payment, colored);
    settle(&mut game);
    assert_eq!(game.object_view(card).controller, actor);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
}

const SNOW_ACTIVATION: CardRules = CardRules {
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    extras: &CardExtras {
        activation_snow_costs: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SNOW_WATCHER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SnowManaMatchingSpellColor(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::AddCastEntryCounters {
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn snow_payment_uses_exact_colored_lots_in_raw_and_indexed_branches() {
    let equipment = Card::from_name("Goldvein Pick").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::Forest, &SNOW_FOREST), (equipment, &SNOW_ACTIVATION)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let source = put(&mut game, actor, "Goldvein Pick", Zone::Battlefield);
    game.state.players[actor.index()].mana = [0, 2, 0, 0, 0, 0];
    let action = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, action.clone());

    let land = put(&mut game, actor, "Forest", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });
    assert!(
        game.observe(actor)
            .mana_lots
            .iter()
            .any(|lot| lot.snow_source)
    );
    act(&mut game, action);
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.snow.unwrap().required, 1);
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    let payment = Action::PayCosts {
        payment: [0, 1, 0, 0, 1, 0],
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == payment)
        .unwrap();
    let revision = game.revision();
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, payment.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, payment);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[actor.index()].mana, [0, 1, 0, 0, 0, 0]);
    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, 21);
}

#[test]
fn equal_color_allocations_record_snow_only_when_used() {
    let watcher = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &SNOW_FOREST),
        (Card::Island, &SNOW_FOREST),
        (watcher, &SNOW_WATCHER),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    put(&mut game, actor, "Goldvein Pick", Zone::Battlefield);
    game.state.players[actor.index()].mana = [0, 0, 0, 0, 1, 0];
    let forest = put(&mut game, actor, "Forest", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: forest });
    let elf = put(&mut game, actor, "Llanowar Elves", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: elf });
    pay(&mut game);
    assert!(matches!(game.state.pending, Pending::ManaLotSpend { .. }));

    let mut ordinary = game.clone();
    act(&mut ordinary, Action::ChooseManaLotSpend { amount: 0 });
    act(&mut game, Action::ChooseManaLotSpend { amount: 1 });
    let event = |branch: &Game| {
        branch
            .state
            .stack
            .iter()
            .find_map(|item| item.actual_cast_event())
            .unwrap()
    };
    assert_eq!(event(&ordinary).snow_mana_spent, 0);
    assert_eq!(event(&game).snow_mana_spent, 1);
    assert_eq!(event(&game).snow_colors, 1 << 4);
    assert_eq!(event(&ordinary).payment, event(&game).payment);
    settle(&mut ordinary);
    settle(&mut game);
    assert_eq!(ordinary.object_view(elf).counters.plus_one, 0);
    assert_eq!(game.object_view(elf).counters.plus_one, 1);

    let mut off_color = scenario(actor);
    put(&mut off_color, actor, "Goldvein Pick", Zone::Battlefield);
    off_color.state.players[actor.index()].mana = [0, 0, 0, 0, 2, 0];
    let island = put(&mut off_color, actor, "Island", Zone::Battlefield);
    act(&mut off_color, Action::TapMana { card: island });
    let archdruid = put(&mut off_color, actor, "Elvish Archdruid", Zone::Hand);
    cast(&mut off_color, archdruid, None);
    assert_eq!(event(&off_color).snow_mana_spent, 1);
    assert_eq!(event(&off_color).snow_colors, 1 << 1);
    settle(&mut off_color);
    assert_eq!(off_color.object_view(archdruid).counters.plus_one, 0);
}
