use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DAY_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::Expression {
                    value: StatValue::IsDayNight(DayNight::Day),
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::SelfEnters,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::DayNightChanged,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ],
    ..CardRules::EMPTY
};
const GRAVE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::DayNightChanged,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const TOGGLE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ToggleDayNight]),
    ..CardRules::EMPTY
};
const NIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Night)],
    ),
    ..CardRules::EMPTY
};
fn resolve(g: &mut Game, name: &str) {
    let active = g.state.active;
    let id = put(g, active, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
}

#[test]
fn ordinary_day_entry_precedes_entry_triggers_and_only_a_real_change_observes_both_zones() {
    let _f = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &DAY_SOURCE),
        (Card::from_name("Llanowar Elves").unwrap(), &GRAVE_OBSERVER),
        (Card::from_name("Opt").unwrap(), &TOGGLE),
        (Card::Shock, &NIGHT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let grave = put(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
    let base = [g.state.players[0].life, g.state.players[1].life];
    resolve(&mut g, "Bear Cub");
    assert_eq!(g.observe(p.other()).day_night, Some(DayNight::Day));
    assert_eq!(g.state.players[0].life, base[0] + 1);
    assert_eq!(g.state.players[1].life, base[1]);
    let night = put(&mut g, p, "Shock", Zone::Hand);
    let choices = g.legal_actions();
    let (index, a) = choices
        .iter()
        .enumerate()
        .find(|(_, a)| matches!(a, Action::Cast { card, .. } if *card == night))
        .unwrap();
    let before = g.snapshot();
    let mut by_index = g.clone();
    by_index.apply_index(p, by_index.revision(), index).unwrap();
    act(&mut g, a.clone());
    settle(&mut g);
    settle(&mut by_index);
    assert_eq!(g.snapshot(), by_index.snapshot());
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    assert_eq!(g.state.players[0].life, base[0] + 3);
    assert_eq!(g.state.players[1].life, base[1] + 3);
    let result = g.snapshot();
    g.restore(&before).unwrap();
    act(&mut g, a.clone());
    settle(&mut g);
    assert_eq!(g.snapshot(), result);
    resolve(&mut g, "Shock");
    assert_eq!(g.state.players[0].life, base[0] + 3);
    assert_eq!(g.state.players[1].life, base[1] + 3);
    g.move_object(grave, Zone::Hand);
    resolve(&mut g, "Opt");
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert_eq!(g.state.players[0].life, base[0] + 5);
    assert_eq!(g.state.players[1].life, base[1] + 3);
}

#[test]
fn setting_night_from_neither_does_not_trigger_and_an_entry_at_night_preserves_it() {
    let _f = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &DAY_SOURCE),
        (Card::from_name("Llanowar Elves").unwrap(), &GRAVE_OBSERVER),
        (Card::from_name("Opt").unwrap(), &TOGGLE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
    let life = g.state.players[p.other().index()].life;
    resolve(&mut g, "Opt");
    resolve(&mut g, "Bear Cub");
    assert_eq!(g.state.players[p.other().index()].life, life);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    g.state.players[p.index()].spells_cast_this_turn = 2;
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    settle(&mut g);
    assert_eq!(g.observe(p.other()).day_night, Some(DayNight::Day));
    assert_eq!(g.state.players[p.other().index()].life, life + 3);
}

#[test]
fn forbidden_entry_cannot_establish_day_and_a_blank_observer_does_not_trigger() {
    let _f = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &DAY_SOURCE),
        (Card::Shock, &NIGHT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let jailer = put(&mut g, p.other(), "Soulless Jailer", Zone::Battlefield);
    g.move_object(bear, Zone::Battlefield);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.observe(p).day_night, None);
    g.move_object(jailer, Zone::Hand);
    g.move_object(bear, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    let aura = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    let life = g.state.players[p.index()].life;
    resolve(&mut g, "Shock");
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    assert_eq!(g.state.players[p.index()].life, life);
}
