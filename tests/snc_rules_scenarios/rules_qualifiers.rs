use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NO_LIFE_GAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PlayersCannotGainLifeThisTurn,
            Instruction::DamageCannotBePreventedThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const UNCAST_TARGET: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::YourUncastSpell)),
        program: &[],
    }],
    ..CardRules::EMPTY
};

#[test]
fn turn_prohibition_blocks_both_seats_and_expires_in_cleanup() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &NO_LIFE_GAIN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for affected in [player, player.other()] {
        assert!(game.observe(affected).life_gain_prohibited);
        game.gain_life(affected, 2);
        assert_eq!(game.state.players[affected.index()].life, 20);
    }
    game.finish_cleanup();
    for affected in [player, player.other()] {
        assert!(!game.observe(affected).life_gain_prohibited);
        game.gain_life(affected, 2);
        assert_eq!(game.state.players[affected.index()].life, 22);
    }
}

#[test]
fn an_uncast_spell_filter_accepts_the_stack_copy_but_not_its_original() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNCAST_TARGET)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let twinferno = put(&mut game, player, "Twinferno", Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let activation = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, Action::AnnounceCast { card: twinferno });
    act(&mut game, Action::ChooseMode { mode: 0 });
    pay(&mut game);
    settle(&mut game);
    cast(&mut game, shock, Some(Target::Player(player.other())));
    reject(&mut game, activation.clone());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::FinishStackTargets);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copied_spell = Target::Stack(copy.id);
    act(&mut game, activation);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(shock),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: copied_spell,
        },
    );
}

const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RETURNER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &GRAVE_CREATURE,
            predicate: &TargetPredicate::PowerAtMostSourcePower,
        })),
        program: &[Instruction::ReturnToBattlefieldUnderControl],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_power_compares_power_instead_of_mana_value_against_death_lki() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURNER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let high_power = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
    let equal_power = put(&mut game, player, "Gingerbrute", Zone::Graveyard);
    let removal = put(&mut game, player, "Murder", Zone::Hand);

    cast(&mut game, removal, Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(high_power),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal_power),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(equal_power).zone, Zone::Battlefield);
    assert_eq!(game.object_view(high_power).zone, Zone::Graveyard);
}

const GROWER: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::GreatestCreaturePowerOrToughness(CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn greatest_power_or_toughness_excludes_source_and_opposing_creatures() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GROWER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(stats(&game, source), (13, 13));
}
