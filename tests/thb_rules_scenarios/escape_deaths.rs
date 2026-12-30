//! LKI for death observers, and live damage-based replacement providers.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const THRESHOLD: &[Instruction] = &[
    Instruction::IfAmountAtLeast {
        value: AmountValue::DeathEventPower,
        minimum: 4,
        skip: 2,
    },
    Instruction::gain_life(2),
    Instruction::Skip(1),
    Instruction::gain_life(1),
];
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: THRESHOLD,
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: THRESHOLD,
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn simultaneous_deaths_use_each_qualifying_creatures_predeath_power() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let p = Player::P1;
    for (boost_self, boost_other, total) in [(0, 0, 22), (2, 0, 23), (2, 1, 24)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.create_tokens(p, Card::from_catalogue_id(5241), 1, false);
        for (id, count) in [(source, boost_self), (other, boost_other)] {
            if count > 0 {
                g.add_counter(id, CounterKind::PlusOne, count);
            }
        }
        let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, sweep, None);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, total);
    }
}

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::EventPlayer, 3)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_death_damages_the_previous_controller_after_the_aura_is_gone() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let stolen = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(stolen)));
    settle(&mut g);
    g.change_controller(g.object_ref(stolen), p.other());
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(stolen)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.last().unwrap().event_player, Some(p.other()));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert_eq!(
        g.state.players[p.other().index()].damage_received_this_turn,
        3
    );
}

const DEALER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileCreatureDamagedBySource),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::damage(1)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn damage_exile_requires_the_exact_live_provider_and_victim_even_in_a_cost_projection() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEALER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    // A second permanent with the same ability never inherits the damage history.
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(shielded, CounterKind::Shield, 1);
    for id in [victim, shielded] {
        branch(
            &mut g,
            Action::Activate {
                card: source,
                ability: 0,
                target: Some(Target::Card(id)),
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        settle(&mut g);
    }
    let snapshot = g.snapshot();
    let reference = g.object_ref(source);
    g.change_controller(reference, p.other());
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p.other(),
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    let refs = [source, victim, shielded].map(|id| g.object_ref(id));
    assert!(world.cost_departures(&refs, Zone::Graveyard, &mut |next| {
        assert_eq!(next.object(source).zone, Zone::Graveyard);
        assert_eq!(next.object(victim).zone, Zone::Exile);
        assert_eq!(next.object(shielded).zone, Zone::Graveyard);
        true
    }));
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.object_view(shielded).zone, Zone::Graveyard);
    for blink in [None, Some(source), Some(victim)] {
        g.restore(&snapshot).unwrap();
        if let Some(id) = blink {
            g.move_object(id, Zone::Hand);
            g.move_object(id, Zone::Battlefield);
        } else {
            g.remove_abilities_exact(&[reference], reference, p, AnimationDuration::Permanent);
        }
        g.move_object(victim, Zone::Graveyard);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    }
}
