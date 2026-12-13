//! Rules supplied by the two faces of Reidane.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const WINTER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSnowLandsEnterTapped],
    }],
    ..CardRules::EMPTY
};
const SNOW: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_LAND_AS_SNOW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn only_opposing_snow_lands_enter_tapped_including_basics_and_prospective_copies() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (giant, &WINTER),
        (Card::Island, &SNOW),
        (Card::GrizzlyBears, &COPY_LAND_AS_SNOW),
    ]);
    let owner = Player::P0;
    for actor in [owner, owner.other()] {
        let mut game = scenario(actor);
        spawn(&mut game, owner, giant, Zone::Battlefield);
        let snow = put(&mut game, actor, "Island", Zone::Hand);
        let ordinary = put(&mut game, actor, "Plains", Zone::Hand);
        let mut snow_branch = game.clone();
        act(&mut snow_branch, Action::PlayLand { card: snow });
        assert!(snow_branch.object_view(snow).snow);
        assert_eq!(snow_branch.object_view(snow).tapped, actor != owner);
        act(&mut game, Action::PlayLand { card: ordinary });
        assert!(!game.object_view(ordinary).tapped);
        let copy = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
        cast(&mut game, copy, None);
        while game.state.pending == Pending::Priority {
            act(&mut game, Action::Pass);
        }
        let choice = Action::ChooseEntryCopy {
            object: Some(game.object_ref(ordinary)),
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert!(game.object_view(copy).snow);
        assert_ne!(game.object_view(copy).kinds & 2, 0);
        assert_eq!(game.object_view(copy).tapped, actor != owner);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::ChooseEntryCopy { object: None });
        settle(&mut indexed);
        assert_eq!(indexed.object_view(copy).card, Card::GrizzlyBears);
        assert_eq!(indexed.object_view(copy).kinds & 2, 0);
        assert!(!indexed.object_view(copy).tapped);
    }
}
