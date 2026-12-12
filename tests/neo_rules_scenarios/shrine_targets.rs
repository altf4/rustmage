//! A reflexive trigger's target restriction samples the board at both checks.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SHRINES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Shrine"),
    basic: false,
    other: false,
    cards_only: false,
});

const REFLEXIVE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        generic: 1,
                        colored: [0; 6],
                    },
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::ToughnessAtMostStat(SHRINES),
            }),
            program: &[Instruction::Destroy],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn shrine_count_limits_reflexive_targets_at_announcement_and_resolution() {
    let card = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(card, &REFLEXIVE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Southern Air Temple", Zone::Battlefield);
    let shrine = put(
        &mut game,
        player,
        "Crescent Island Temple",
        Zone::Battlefield,
    );
    put(
        &mut game,
        player.other(),
        "Kyoshi Island Plaza",
        Zone::Battlefield,
    );
    let valid = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, player, card, Zone::Hand);
    cast(&mut game, source, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut game, target(valid));
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(valid).zone, Zone::Battlefield);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    reject(&mut game, target(large));
    act(&mut game, target(valid));
    let mut removed = game.clone();
    removed.move_object(shrine, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.object_view(valid).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
}
