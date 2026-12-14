use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        &[Instruction::Mill(
            PlayerSet::TargetController,
            MillAmount::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};
const RELIC: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreatureRecipientScaling {
            value: StatValue::SourceColorCountMatches(ColorCount::Exactly(0)),
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    ..CardRules::EMPTY
};
const CHANGE_TRIBE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Cleric"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};
const WATCH_DEATH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::IfEventObjectSubtype {
                subtype: "Cleric",
                skip: 2,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
            Instruction::ExileEventGraveyardCard,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn controller_mill_uses_the_chosen_creatures_control_at_resolution() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &MILL)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    let mut decline = game.clone();
    announce(&mut decline, spell, &[]);
    settle(&mut decline);
    assert_eq!(decline.state.players[player.index()].library.len(), 8);
    assert_eq!(decline.state.players[opponent.index()].library.len(), 8);

    announce(&mut game, spell, &[Target::Card(creature)]);
    game.record_control(game.object_ref(creature), opponent, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].library.len(), 8);
    assert_eq!(game.state.players[opponent.index()].library.len(), 6);
}

#[test]
fn recipient_color_count_follows_type_layers_and_control() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &RELIC)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, bow, Zone::Battlefield);
    let own = put(&mut game, player, "Meteor Golem", Zone::Battlefield);
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Meteor Golem", Zone::Battlefield);
    assert_eq!(stats(&game, own), (5, 5));
    assert_eq!(stats(&game, colored), (2, 2));
    assert_eq!(stats(&game, other), (3, 3));

    game.set_color_effects(&[own], 2, AnimationDuration::Permanent);
    game.set_color_effects(&[colored], 0, AnimationDuration::Permanent);
    assert_eq!(stats(&game, own), (3, 3));
    assert_eq!(stats(&game, colored), (4, 4));
    game.record_control(game.object_ref(other), player, None);
    assert_eq!(stats(&game, other), (5, 5));
    game.move_object(provider, Zone::Graveyard);
    assert_eq!(stats(&game, colored), (2, 2));
    assert_eq!(stats(&game, other), (3, 3));
}

#[test]
fn departure_subtype_uses_the_exact_dead_creatures_last_battlefield_type() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(opt, &CHANGE_TRIBE), (Card::GoblinPiker, &WATCH_DEATH)]);
    let player = Player::P0;
    for cleric_on_battlefield in [false, true] {
        let mut game = scenario(player);
        let observer = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        if cleric_on_battlefield {
            let spell = spawn(&mut game, player, opt, Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(creature)));
            settle(&mut game);
            assert!(game.object_view(creature).has_subtype("Cleric"));
        }
        let shock = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(creature)));
        settle(&mut game);
        let resulting_zone = if cleric_on_battlefield {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        assert_eq!(game.object_view(creature).zone, resulting_zone);
        assert!(!game.object_view(creature).has_subtype("Cleric"));
        assert_eq!(game.object_view(observer).counters.plus_one, 1);
        assert_eq!(
            game.state.players[player.index()].life,
            20 + i128::from(cleric_on_battlefield)
        );
    }
}
