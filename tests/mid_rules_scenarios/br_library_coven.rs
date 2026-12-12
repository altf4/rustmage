use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
const AUGUR: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayLandFromLibraryTop],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTopIf {
                filter: CastFilter::Creature,
                value: StatValue::DistinctControlledCreaturePowers,
                minimum: 3,
            }],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn ordinary_top_creature_casting_requires_live_coven_independent_of_land_and_private_look() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &AUGUR)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let augur = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut g, p, "Hill Giant", Zone::Library);
        let land = put(&mut g, p, "Island", Zone::Library);
        assert_eq!(g.visible_library_top(p, p), Some(g.object_ref(land)));
        assert_eq!(g.visible_library_top(p.other(), p), None);
        act(&mut g, Action::PlayLand { card: land });
        put(&mut g, p, "Bear Cub", Zone::Battlefield);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let action = Action::AnnounceCast { card: target };
        reject(&mut g, action.clone());
        let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        assert_eq!(g.visible_library_top(p, p), Some(g.object_ref(target)));
        assert_eq!(g.visible_library_top(p.other(), p), None);
        let snapshot = g.snapshot();
        let revision = g.revision();
        let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
        let mut removed = g.clone();
        removed.move_object(elf, Zone::Graveyard);
        reject(&mut removed, action.clone());
        assert_eq!(
            removed.visible_library_top(p, p),
            Some(removed.object_ref(target))
        );
        removed.move_object(augur, Zone::Graveyard);
        assert_eq!(removed.visible_library_top(p, p), None);
        let mut off_turn = g.clone();
        off_turn.state.step = Step::Upkeep;
        reject(&mut off_turn, action.clone());
        let opt = put(&mut off_turn, p, "Opt", Zone::Library);
        reject(&mut off_turn, Action::AnnounceCast { card: opt });
        assert_eq!(g.apply_index(p, revision, index), Ok(()));
        pay(&mut g);
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().origin,
            Zone::Library
        );
        g.restore(&snapshot).unwrap();
        act(&mut g, action);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Battlefield);
    }
}
