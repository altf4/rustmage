//! A poison threshold gates keyword grants to creatures with a live Toxic instance.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const GRANTOR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledToxicCreatureKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};

const TOXIC: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::GrantToxic {
            subject: Subject::Targets,
            amount: 1,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn toxic_keyword_grant_follows_later_grants_removal_and_live_poison() {
    let source = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(source, &GRANTOR), (Card::Shock, &TOXIC)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let toxin = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, toxin, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 1);
        assert!(!game.keywords(creature).contains(Keywords::LIFELINK));

        game.state.players[other.index()].poison_counters = 3;
        assert!(game.keywords(creature).contains(Keywords::LIFELINK));
        let aura = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 0);
        assert!(!game.keywords(creature).contains(Keywords::LIFELINK));

        let second = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, second, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 1);
        assert!(game.keywords(creature).contains(Keywords::LIFELINK));
    }
}
