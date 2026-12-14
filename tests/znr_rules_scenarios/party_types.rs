use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ROLES: &[&str] = &["Cleric", "Rogue", "Warrior", "Wizard"];
const ROLE_BUNDLE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::IntrinsicCreatureSubtypes(ROLES)],
    }],
    ..CardRules::EMPTY
};
const WATCH_ROGUE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Rogue"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const RETURN_WIZARD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Subtype("Wizard"),
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
const SILENCE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};
const CHANGE_TYPE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Cat"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn check_bundle(game: &Game, id: CardId, zone: Zone) {
    let object = game.object_view(id);
    assert_eq!(object.zone, zone);
    assert!(object.has_subtype("Bear"));
    assert!(!object.has_subtype("Dragon"));
    for &role in ROLES {
        assert!(object.has_subtype(role), "{zone:?} {role}");
        assert!(object.granted_subtypes.contains(role), "{zone:?} {role}");
    }
}

#[test]
fn intrinsic_role_bundle_projects_in_all_zones_and_on_the_actual_cast() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ROLE_BUNDLE),
        (Card::HillGiant, &WATCH_ROGUE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    for &role in ROLES {
        assert!(Card::GrizzlyBears.has_subtype(role));
        assert!(SearchFilter::Subtype(role).matches(Card::GrizzlyBears));
    }
    assert_eq!(
        GrantedSubtypes::default()
            .creature_type_set(Card::GrizzlyBears)
            .count(),
        5
    );
    assert!(!SearchFilter::Subtype("Dragon").matches(Card::GrizzlyBears));
    for zone in [Zone::Library, Zone::Graveyard, Zone::Exile, Zone::Command] {
        let candidate = spawn(&mut game, player, Card::GrizzlyBears, zone);
        check_bundle(&game, candidate, zone);
    }
    spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    check_bundle(&game, bear, Zone::Hand);
    assert!(game.proposed_spell_has_subtype(
        player,
        game.object_ref(bear),
        Card::GrizzlyBears,
        "Wizard"
    ));
    cast(&mut game, bear, None);
    check_bundle(&game, bear, Zone::Stack);
    settle(&mut game);
    check_bundle(&game, bear, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn a_typed_graveyard_target_can_use_the_intrinsic_bundle() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ROLE_BUNDLE),
        (Card::Divination, &RETURN_WIZARD),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let other = spawn(&mut game, player, Card::HillGiant, Zone::Graveyard);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut game, target(other));
    act(&mut game, target(bear));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    check_bundle(&game, bear, Zone::Hand);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn ability_removal_leaves_the_type_cda_but_later_type_setting_overrides_it() {
    let silence = Card::from_name("Opt").unwrap();
    let change = Card::from_name("Unsummon").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ROLE_BUNDLE),
        (silence, &SILENCE),
        (change, &CHANGE_TYPE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let silence = spawn(&mut game, player, silence, Zone::Hand);
    cast(&mut game, silence, Some(Target::Card(bear)));
    settle(&mut game);
    check_bundle(&game, bear, Zone::Battlefield);

    let change = spawn(&mut game, player, change, Zone::Hand);
    cast(&mut game, change, Some(Target::Card(bear)));
    settle(&mut game);
    let object = game.object_view(bear);
    assert!(object.has_subtype("Cat"));
    assert!(!object.has_subtype("Bear"));
    assert!(ROLES.iter().all(|role| !object.has_subtype(role)));
}

#[test]
fn copy_recipe_preserves_the_bundle_only_when_it_preserves_creature_subtypes() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ROLE_BUNDLE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let copied = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let exact = game.object_ref(copied);
    let plain = CopyRecipe::new(Card::GrizzlyBears);
    game.set_copy_recipe(exact, plain);
    check_bundle(&game, copied, Zone::Battlefield);
    game.set_copy_recipe(exact, plain.with_creature_form("Cat", 0, (3, 3)));
    let object = game.object_view(copied);
    assert!(object.has_subtype("Cat"));
    assert!(!object.has_subtype("Bear"));
    assert!(ROLES.iter().all(|role| !object.has_subtype(role)));
}
