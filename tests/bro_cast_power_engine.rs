use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PAYMENT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ManaSpentAboveSourcePower(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const POWER_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreaturePowerAtLeast(5),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const LARGE: CardRules = CardRules {
    effect: Effect::Creature(5, 1),
    ..CardRules::EMPTY
};

#[test]
fn spent_mana_strictly_exceeds_current_or_last_known_power_at_both_checks() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PAYMENT_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opt = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, opt, Some(Target::Player(player.other())));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let giant = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, giant, None);
    assert_eq!(game.state.stack.len(), 2);
    for (growth, leave, expected) in [(0, false, 21), (3, false, 20), (0, true, 21), (3, true, 20)]
    {
        let mut branch = game.clone();
        branch.state.objects[source as usize].growth.power = growth;
        if leave {
            branch.move_object(source, Zone::Hand);
            branch.move_object(source, Zone::Battlefield);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[player.index()].life, expected);
    }
}

#[test]
fn creature_power_filter_uses_the_qualifying_spell_as_cast() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Candy Trail").unwrap(), &POWER_OBSERVER),
        (Card::GrizzlyBears, &LARGE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let excluded = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, excluded, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    let large = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, large, None);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
}
