//! Land plays share a per-player allowance and prohibition, even during resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    PermanentType,
    cards::{authored::CardRules, *},
    engine::*,
};

const BAN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControllerLandPlaysProhibited],
    }],
    ..CardRules::EMPTY
};
const ACCESS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::GraveyardPermanentTypes,
            StaticAbilityFragment::AdditionalLandPlays(1),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn controller_land_play_prohibition_covers_every_origin_and_additional_plays() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BAN), (Card::GrizzlyBears, &ACCESS)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let restriction = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let permission = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let permission = g.object_ref(permission);
        put(&mut g, p, "Conduit of Worlds", Zone::Battlefield);
        put(&mut g, p, "Augur of Autumn", Zone::Battlefield);
        let grave = put(&mut g, p, "Island", Zone::Graveyard);
        let exile = put(&mut g, p, "Swamp", Zone::Exile);
        g.grant_exile_play_permission(p, g.object_ref(exile), false);
        let land = put(&mut g, p, "Forest", Zone::Hand);
        let library = put(&mut g, p, "Mountain", Zone::Library);
        let modal = put(&mut g, p, "Tangled Florahedron", Zone::Hand);
        let back = put(&mut g, p, "Tangled Florahedron", Zone::Graveyard);
        let actions = [
            Action::PlayLand { card: land },
            Action::PlayLand { card: grave },
            Action::PlayLand { card: exile },
            Action::PlayLand { card: library },
            Action::PlayLandBack { card: modal },
            Action::PlayGraveyardPermanent {
                card: grave,
                permission,
                permanent_type: PermanentType::Land,
            },
            Action::PlayPermittedLandBack {
                object: g.object_ref(back),
                permission: LandPlayPermission::GraveyardType { source: permission },
            },
        ];
        assert_eq!(
            g.observe(p).known_library_top[p.index()].unwrap().object,
            g.object_ref(library)
        );
        assert!(g.observe(q).known_library_top[p.index()].is_none());
        let source = g.object_ref(restriction);
        for spent in [false, true] {
            g.state.land_played = spent;
            let blocked = g.legal_actions();
            let mut moved = g.clone();
            moved.record_control(source, q, None);
            let available = moved.legal_actions();
            let mut blank = g.clone();
            blank.remove_abilities_exact(&[source], source, p, AnimationDuration::EndOfTurn);
            let enabled = blank.legal_actions();
            for play in &actions {
                assert!(!blocked.contains(play), "{play:?}");
                reject(&mut g, play.clone());
                assert!(enabled.contains(play), "{play:?}");
                let index = available
                    .iter()
                    .position(|a| a == play)
                    .unwrap_or_else(|| panic!("missing {play:?}"));
                let mut raw = moved.clone();
                let mut indexed = moved.clone();
                act(&mut raw, play.clone());
                indexed.apply_index(p, moved.revision(), index).unwrap();
                assert_eq!(indexed.snapshot(), raw.snapshot());
            }
        }
        // Front-face spells are unaffected even while their back-face land is illegal.
        cast(&mut g, modal, None);
        settle(&mut g);
        assert!(g.is_creature(modal));
    }
}

#[test]
fn land_prohibition_blocks_play_during_resolution_but_allows_putting_onto_battlefield() {
    const PLAY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RevealLibraryTopPlayFreeElseExile],
        ),
        ..CardRules::EMPTY
    };
    const PUT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::in_your_graveyard(LAND_KIND))),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &BAN),
        (Card::Shock, &PLAY),
        (Card::Divination, &PUT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let ban = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Library);
    let play = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let mut permitted = g.clone();
    permitted.move_object(ban, Zone::Exile);
    cast(&mut permitted, play, None);
    act(&mut permitted, Action::Pass);
    act(&mut permitted, Action::Pass);
    act(&mut permitted, Action::PlayLand { card: land });
    assert!(permitted.state.land_played);
    cast(&mut g, play, None);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert!(!g.state.land_played);
    let grave = put(&mut g, p, "Mountain", Zone::Graveyard);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(grave)));
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Battlefield);
    assert!(!g.state.land_played);
}
