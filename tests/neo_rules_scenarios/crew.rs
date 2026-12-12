//! Paying for Crew and resolving Crew are distinct rules events.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CREW: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[Instruction::Crew { minimum: 3 }],
    sorcery: false,
    once_per_turn: false,
};

const VEHICLE: CardRules = CardRules {
    activated: &[CREW],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesCrewed {
                first_each_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesCrewed {
                first_each_turn: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        },
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PILOT: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CREW_VEHICLES_PLUS_TWO,
    ..CardRules::EMPTY
};

const AURA_SPEC: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};

const ARREST: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AURA_SPEC),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCannotCrewVehicles],
    }],
    extras: &CardExtras {
        aura: Some(AURA_SPEC),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

fn announce_crew(vehicle: CardId) -> Action {
    Action::AnnounceActivate {
        card: vehicle,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pay_crew(game: &mut Game, vehicle: CardId, pilot: CardId) {
    act(game, announce_crew(vehicle));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    let object = game.object_ref(pilot);
    act(game, Action::ChooseCrewer { object });
    act(game, Action::FinishCrew);
}

fn resolve_triggers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("crew trigger resolution budget exceeded");
}

#[test]
fn resolving_crew_counts_only_the_first_resolution_on_each_exact_vehicle() {
    let vehicle_card = Card::from_name("Broadcast Rambler").unwrap();
    let _rules = fixture_rules::activate(&[
        (vehicle_card, &VEHICLE),
        (Card::GrizzlyBears, &PILOT),
        (Card::Counterspell, &COUNTER_ABILITY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = spawn(&mut game, player, vehicle_card, Zone::Battlefield);
    let pilots: Vec<_> = (0..4)
        .map(|_| spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield))
        .collect();
    let initial_life = game.state.players[player.index()].life;
    pay_crew(&mut game, vehicle, pilots[0]);
    let counter_target = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    let counter = spawn(&mut game, player.other(), Card::Counterspell, Zone::Hand);
    cast(&mut game, counter, Some(Target::Stack(counter_target)));
    settle(&mut game);
    assert!(!game.is_creature(vehicle));
    assert_eq!(game.state.players[player.index()].life, initial_life);

    pay_crew(&mut game, vehicle, pilots[1]);
    let saved = game.snapshot();
    resolve_triggers(&mut game);
    assert!(game.is_creature(vehicle));
    assert_eq!(game.state.players[player.index()].life, initial_life + 5);
    let first = game.snapshot();
    game.restore(&saved).unwrap();
    resolve_triggers(&mut game);
    assert_eq!(game.snapshot(), first);
    pay_crew(&mut game, vehicle, pilots[2]);
    resolve_triggers(&mut game);
    assert_eq!(game.state.players[player.index()].life, initial_life + 6);

    game.move_object(vehicle, Zone::Exile);
    game.move_object(vehicle, Zone::Battlefield);
    pay_crew(&mut game, vehicle, pilots[3]);
    resolve_triggers(&mut game);
    assert_eq!(game.state.players[player.index()].life, initial_life + 11);
}

#[test]
fn vehicle_only_power_and_attachment_restrictions_apply_to_actual_crew_costs() {
    let vehicle_card = Card::from_name("Broadcast Rambler").unwrap();
    let aura_card = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[
        (vehicle_card, &VEHICLE),
        (aura_card, &ARREST),
        (Card::GrizzlyBears, &PILOT),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let vehicle = spawn(&mut game, player, vehicle_card, Zone::Battlefield);
    let pilot = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let mount = put(&mut game, player, "Unswerving Sloth", Zone::Battlefield);
    assert_eq!(game.crew_saddle_power(pilot, vehicle, "Vehicle"), 3);
    assert_eq!(game.crew_saddle_power(pilot, mount, "Mount"), 1);
    // The Mount itself must not be available to crew the Vehicle.
    game.state.objects[mount as usize].tapped = true;
    assert!(game.legal_actions().contains(&announce_crew(vehicle)));
    let aura = spawn(&mut game, player, aura_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(pilot)));
    settle(&mut game);
    reject(&mut game, announce_crew(vehicle));
    let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    act(&mut game, announce_crew(vehicle));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let ineligible = game.object_ref(pilot);
    reject(&mut game, Action::ChooseCrewer { object: ineligible });
    let legal = game.object_ref(other);
    act(&mut game, Action::ChooseCrewer { object: legal });
    act(&mut game, Action::FinishCrew);
    resolve_triggers(&mut game);
    assert!(game.is_creature(vehicle));
    game.move_object(aura, Zone::Graveyard);
    pay_crew(&mut game, vehicle, pilot);
    assert!(game.object_view(pilot).tapped);
}
