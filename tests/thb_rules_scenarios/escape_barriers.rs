//! Casting from a graveyard and moving a card directly are separate game actions.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const BARRIERS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::GraveyardCreatureEntryProhibited],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromGraveyardProhibited],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_barriers_allow_noncreature_entry_library_entry_and_land_play() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &BARRIERS)]);
    for actor in [Player::P0, Player::P1] {
        let mut game = scenario(actor);
        let blocker = put(&mut game, actor.other(), "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, actor, "Think Twice", Zone::Graveyard);
        let creature = put(&mut game, actor, "Hill Giant", Zone::Graveyard);
        let opposing = put(&mut game, actor.other(), "Hill Giant", Zone::Graveyard);
        let library = put(&mut game, actor, "Hill Giant", Zone::Library);
        let relic = put(&mut game, actor, "Goldvein Pick", Zone::Graveyard);
        let land = put(&mut game, actor, "Forest", Zone::Graveyard);
        for id in [creature, land] {
            game.grant_graveyard_permission(actor, game.object_ref(id), GraveyardCastKind::Play);
        }
        let flashback = Action::AnnounceFlashback { card: spell };
        reject(&mut game, flashback.clone());
        assert!(!game.legal_actions().iter().any(|a| {
            matches!(a, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == creature)
        }));
        for id in [creature, opposing] {
            let exact = game.object_ref(id);
            assert!(!game.move_object(id, Zone::Battlefield).moved);
            assert_eq!(game.object_ref(id), exact);
        }
        branch(&mut game, Action::PlayLand { card: land });
        for id in [land, library, relic] {
            if id != land {
                assert!(game.move_object(id, Zone::Battlefield).moved);
            }
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
        assert!(game.move_object(blocker, Zone::Graveyard).moved);
        assert!(game.legal_actions().contains(&flashback));
        assert!(game.move_object(opposing, Zone::Battlefield).moved);
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    }
}
