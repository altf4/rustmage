//! An acquired dies trigger follows the exact creature spell into play.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const GRAVEYARD: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
        spells: CastFilter::CreatureSubtype("Dragon"),
        maximum_mana_value: None,
        lands: false,
        granted_trigger: None,
    }],
}];
const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CastFromOwnGraveyard(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreatureSubtype("Dragon"),
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCastSpellTrigger(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDepartedSource],
        },
    ],
    static_groups: GRAVEYARD,
    extras: &CardExtras {
        static_ability_groups: GRAVEYARD,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DRAGON: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    ..CardRules::EMPTY
};

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn kill(game: &mut Game, card: CardId) {
    game.move_object(card, Zone::Graveyard);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn exact_cast_grant_survives_grantor_departure_and_ends_on_reentry() {
    let dragon = Card::from_name("Nova Hellkite").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT), (dragon, &DRAGON)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let grantor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let from_yard = spawn(&mut game, player, dragon, Zone::Graveyard);
        let another = spawn(&mut game, player, dragon, Zone::Graveyard);
        let from_hand = spawn(&mut game, player, dragon, Zone::Hand);
        let other_type = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let route = |a: &Action, id| matches!(a, Action::AnnounceSourceGraveyard { card, .. } if *card == id);
        assert!(!game.legal_actions().iter().any(|a| route(a, other_type)));

        cast(&mut game, from_hand, None);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        kill(&mut game, from_hand);
        settle(&mut game);
        assert_eq!(game.object_view(from_hand).zone, Zone::Graveyard);

        choose(&mut game, |a| route(a, from_yard));
        pay(&mut game);
        assert_eq!(game.state.stack.len(), 2);
        resolve_top(&mut game);
        let grant_resolved = game.snapshot();
        settle(&mut game);
        assert!(!game.legal_actions().iter().any(|a| route(a, another)));

        game.restore(&grant_resolved).unwrap();
        game.move_object(grantor, Zone::Graveyard);
        resolve_top(&mut game);
        assert_eq!(game.object_view(from_yard).zone, Zone::Battlefield);
        kill(&mut game, from_yard);
        let mut new_incarnation = game.clone();
        new_incarnation.move_object(from_yard, Zone::Exile);
        new_incarnation.move_object(from_yard, Zone::Graveyard);
        settle(&mut new_incarnation);
        assert_eq!(new_incarnation.object_view(from_yard).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(from_yard).zone, Zone::Exile);

        game.restore(&grant_resolved).unwrap();
        let scatter = put(&mut game, player.other(), "Essence Scatter", Zone::Hand);
        game.state.priority = player.other();
        game.state.passes = 0;
        cast(&mut game, scatter, Some(Target::Spell(from_yard)));
        settle(&mut game);
        assert_eq!(game.object_view(from_yard).zone, Zone::Graveyard);
        game.move_object(from_yard, Zone::Battlefield);
        kill(&mut game, from_yard);
        settle(&mut game);
        assert_eq!(game.object_view(from_yard).zone, Zone::Graveyard);
    }
}
