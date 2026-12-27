//! Dominaria shared mechanics exercised through played typed fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const LEGENDARY_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::IfTargetLegendary { group: 0, skip: 2 },
            Instruction::SelectGroup(0),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_target_branch_uses_the_live_incarnation_and_independent_fight() {
    let spell = Card::from_name("Titanic Growth").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LEGENDARY_FIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let primary = put(
        &mut game,
        player,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let blueprint = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let fight = spawn(&mut game, player, spell, Zone::Hand);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    let bounce = put(&mut game, player, "Disperse", Zone::Hand);
    let primary_ref = game.object_ref(primary);

    announce(
        &mut game,
        fight,
        &[Target::Card(primary), Target::Card(victim)],
    );
    let mut only_primary = game.clone();
    cast(&mut only_primary, bounce, Some(Target::Card(victim)));
    settle(&mut only_primary);
    assert_eq!(only_primary.object_view(victim).zone, Zone::Hand);
    assert_eq!(only_primary.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(only_primary.object_view(primary).damage, 0);

    let mut only_victim = game.clone();
    cast(&mut only_victim, bounce, Some(Target::Card(primary)));
    settle(&mut only_victim);
    assert_eq!(only_victim.object_view(primary).zone, Zone::Hand);
    assert_eq!(only_victim.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(only_victim.object_view(victim).damage, 0);

    let mut ordinary = game.clone();
    announce(
        &mut ordinary,
        polymorph,
        &[Target::Card(primary), Target::Card(blueprint)],
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.object_ref(primary), primary_ref);
    assert!(!ordinary.object_view(primary).is_legendary());
    assert_eq!(ordinary.counter_count(primary, CounterKind::PlusOne), 0);
    assert_eq!(ordinary.object_view(primary).damage, 2);
    assert_eq!(ordinary.object_view(victim).zone, Zone::Graveyard);

    settle(&mut game);
    assert_eq!(game.object_ref(primary), primary_ref);
    assert_eq!(game.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(primary).damage, 2);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}
