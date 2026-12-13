use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SECOND_CAST: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastOrdinal(2),
        targets: one(TargetRule::Creature),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const ENTERING_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::SubtypeAny(&[
            "Angel", "Cleric",
        ])),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::EnteringCreatureToughness,
        )],
    }],
    ..CardRules::EMPTY
};

const DEATH_POWER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiesWithPowerAtLeast(3),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const VEHICLE_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CrewVehiclesWithToughness],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const BINDING_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::TapAttached,
            Instruction::AttachedCreaturePowerDamagePlayers(PlayerSet::Controller),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_aura_entry_can_make_its_enchanted_creature_damage_the_auras_controller_after_departure() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &BINDING_AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let binding = put(&mut game, player, aura.name(), Zone::Hand);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, binding, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    cast(&mut game, growth, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    let mut departed = game.clone();
    assert!(departed.move_object(binding, Zone::Graveyard).moved);
    assert!(departed.move_object(bearer, Zone::Graveyard).moved);
    settle(&mut departed);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 15);
    assert_eq!(departed.state.players[player.index()].life, 15);
    assert!(game.object_view(bearer).tapped);
    assert_eq!(game.state.players[player.other().index()].life, 20);
}

#[test]
fn second_cast_entry_uses_the_exact_spells_ordinal_after_a_third_cast() {
    let card = Card::from_name("Savannah Lions").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SECOND_CAST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Shock", Zone::Hand);
    let second = put(&mut game, player, card.name(), Zone::Hand);
    let third = put(&mut game, player, "Shock", Zone::Hand);
    let recipient = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, first, Some(Target::Player(player.other())));
    settle(&mut game);
    cast(&mut game, second, None);
    cast(&mut game, third, Some(Target::Player(player.other())));
    assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 3);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);

    assert!(game.move_object(second, Zone::Hand).moved);
    assert!(game.move_object(second, Zone::Battlefield).moved);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
}

#[test]
fn an_entry_life_trigger_reads_both_live_toughness_and_latest_departure_toughness() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ENTERING_TOUGHNESS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let entrant = put(&mut game, player, "Youthful Valkyrie", Zone::Hand);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, entrant, None);
    pass_pair(&mut game);
    cast(&mut game, growth, Some(Target::Card(entrant)));
    pass_pair(&mut game);
    let expected = i128::from(20) + game.stats(entrant).toughness;
    let mut departed = game.clone();
    assert!(departed.move_object(entrant, Zone::Graveyard).moved);
    assert!(departed.move_object(entrant, Zone::Battlefield).moved);
    settle(&mut game);
    settle(&mut departed);
    assert_eq!(game.state.players[player.index()].life, expected);
    assert_eq!(departed.state.players[player.index()].life, expected + 3);
}

#[test]
fn dying_creature_checks_signed_power_before_it_queues_a_trigger() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH_POWER)]);
    let player = Player::P0;
    for power_bonus in [0, 1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[source as usize].growth.power = power_bonus;
        let lethal = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, lethal, Some(Target::Card(source)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.len(), power_bonus as usize);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20 + power_bonus);
    }
}

#[test]
fn the_toughness_contributor_can_crew_a_vehicle_and_cannot_saddle_a_mount() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VEHICLE_TOUGHNESS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let contributor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Mobile Homestead", Zone::Battlefield);
    let mount = put(&mut game, player, "Giant Beaver", Zone::Battlefield);
    let cost = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, cost(mount));
    act(&mut game, cost(vehicle));
    let object = game.object_ref(contributor);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(contributor).tapped);
    assert!(game.object_view(vehicle).is_creature());
}
