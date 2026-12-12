//! Keywords inherited by a bearer track the exact cards exiled by its Equipment.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEventGraveyardCardLinked],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachedLinkedExileKeywords(
            Keywords::PROTECTION_ABILITIES
                .union(Keywords::HASTE)
                .union(Keywords::FLYING),
        )],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn dead_bearers_donate_keywords_and_qualified_protection_only_while_linked() {
    let owner = Player::P0;
    let artifact = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EQUIPMENT)]);
    let mut game = scenario(owner);
    let equipment = spawn(&mut game, owner, artifact, Zone::Battlefield);
    let source = game.object_ref(equipment);
    let roadrunner = put(&mut game, owner, "Resilient Roadrunner", Zone::Battlefield);
    let flyer = put(&mut game, owner, "Spectral Sailor", Zone::Battlefield);
    let bearer = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    for donor in [roadrunner, flyer] {
        assert!(game.attach_equipment(source, game.object_ref(donor)));
        let removal = put(&mut game, owner, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(donor)));
        settle(&mut game);
        assert_eq!(game.object_view(donor).zone, Zone::Exile);
    }
    assert!(game.attach_equipment(source, game.object_ref(bearer)));
    assert!(
        game.keywords(bearer)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    let protected = |g: &Game| g.protected_from_subtype(bearer, |subtype| subtype == "Coyote");
    assert!(protected(&game));
    assert!(!game.protected_from_subtype(bearer, |subtype| subtype == "Wolf"));
    let mut detached = game.clone();
    detached.move_object(equipment, Zone::Hand);
    assert!(!protected(&detached));
    assert!(!detached.keywords(bearer).contains(Keywords::FLYING));
    game.move_object(roadrunner, Zone::Graveyard);
    game.move_object(roadrunner, Zone::Exile);
    assert!(!protected(&game));
    assert!(!game.keywords(bearer).contains(Keywords::HASTE));
    assert!(game.keywords(bearer).contains(Keywords::FLYING));
}
