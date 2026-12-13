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
