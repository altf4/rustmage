//! Player-wide form changes and protection that preserves attached Auras.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const MASS_FORM: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ChangePlayerCreatureForm {
            players: PlayerSet::Targeted,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Frog"]),
                base: Some((1, 1)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: Some(colors::BLUE),
            remove_abilities: true,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mass_form_freezes_one_cohort_and_expires_all_layers() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &MASS_FORM)]);
    for controller in [P, Q] {
        let mut game = scenario(P);
        let spell = spawn(&mut game, P, opt, Zone::Hand);
        let subject = put(&mut game, controller, "Ornithopter", Zone::Battlefield);
        let land = put(&mut game, controller, "Island", Zone::Battlefield);
        let other = put(
            &mut game,
            controller.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(subject, CounterKind::PlusOne, 2);
        game.grant_keyword_effects(&[subject], game.object_ref(subject), Keywords::HEXPROOF);
        cast(&mut game, spell, Some(Target::Player(controller)));
        let entrant = put(&mut game, controller, "Serra Angel", Zone::Battlefield);
        settle(&mut game);
        let view = game.object_view(subject);
        assert_eq!(view.kinds, ARTIFACT_KIND | CREATURE_KIND);
        assert!(view.has_subtype("Frog") && !view.has_subtype("Thopter"));
        assert_eq!(view.colors, colors::BLUE);
        assert_eq!((view.power, view.toughness), (3, 3));
        assert!(!view.keywords.contains(Keywords::FLYING));
        assert!(!view.keywords.contains(Keywords::HEXPROOF));
        assert!(game.has_subtype(entrant, "Frog"));
        assert!(!game.has_subtype(land, "Frog"));
        assert!(!game.has_subtype(other, "Frog"));
        game.change_controller(game.object_ref(subject), controller.other());
        assert!(game.has_subtype(subject, "Frog"));
        game.grant_keyword_effects(&[subject], game.object_ref(subject), Keywords::TRAMPLE);
        assert!(game.keywords(subject).contains(Keywords::TRAMPLE));
        game.move_object(entrant, Zone::Exile);
        game.move_object(entrant, Zone::Battlefield);
        assert!(game.has_subtype(entrant, "Angel"));
        assert!(game.keywords(entrant).contains(Keywords::FLYING));
        game.finish_cleanup();
        let view = game.object_view(subject);
        assert!(view.has_subtype("Thopter") && !view.has_subtype("Frog"));
        assert_eq!(view.colors, 0);
        assert_eq!((view.power, view.toughness), (2, 4));
        assert!(view.keywords.contains(Keywords::FLYING));
        assert!(!view.keywords.contains(Keywords::TRAMPLE));
    }
}

const COLOR_WARD: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentColorProtectionPreservingAuras,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn color_protection_preserves_enchanting_but_rejects_targets_and_independent_protection_still_applies()
 {
    let ward = Card::from_name("Pacifism").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(ward, &COLOR_WARD), (opt, &MASS_FORM)]);
    let mut game = scenario(P);
    let subject = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let original = game.object_ref(subject);
    let armor = put(&mut game, P, "Blanchwood Armor", Zone::Hand);
    let source = spawn(&mut game, P, ward, Zone::Hand);
    for aura in [armor, source] {
        cast(&mut game, aura, Some(Target::Card(subject)));
        settle(&mut game);
    }
    let has_protection = |game: &Game| {
        game.object_view(subject).static_grant_available(
            game.object_ref(source),
            ward,
            GrantedStaticRule::ProtectionFromEachColorPreservingAuras,
        )
    };
    assert!(has_protection(&game));
    assert_eq!(stats(&game, subject), (4, 4));
    for aura in [armor, source] {
        assert_eq!(game.object_view(aura).attached_to, Some(original));
        assert!(game.battlefield_aura_can_enchant(aura, original));
    }
    assert!(game.aura_can_enchant(ward, P, original));
    let later = spawn(&mut game, P, ward, Zone::Hand);
    let removal = put(&mut game, P, "Murder", Zone::Hand);
    for id in [later, removal] {
        assert!(!game.legal_actions().iter().any(|action| matches!(action,
            Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == id
        )));
        reject(&mut game, Action::AnnounceCast { card: id });
    }
    let mut ordinary = game.clone();
    ordinary.grant_keyword_effects(&[subject], original, Keywords::PROTECTION_WHITE);
    ordinary.state_based_actions();
    assert_eq!(ordinary.object_view(source).zone, Zone::Graveyard);
    assert_eq!(ordinary.object_view(armor).attached_to, Some(original));
    assert_eq!(stats(&ordinary, subject), (2, 2));

    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(P)));
    settle(&mut game);
    assert!(!has_protection(&game));
    assert_eq!(stats(&game, subject), (3, 3));
    let mut removed = game.clone();
    cast(&mut removed, removal, Some(Target::Card(subject)));
    settle(&mut removed);
    assert_eq!(removed.object_view(subject).zone, Zone::Graveyard);
    assert_eq!(removed.object_view(source).zone, Zone::Graveyard);
    game.finish_cleanup();
    assert!(has_protection(&game));
    assert_eq!(stats(&game, subject), (4, 4));
}

#[test]
fn color_protection_observes_equipment_blockers_and_damage_prevention_order() {
    let ward = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(ward, &COLOR_WARD)]);
    let mut game = scenario(P);
    let subject = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let original = game.object_ref(subject);
    let sword = put(&mut game, P, "Embercleave", Zone::Battlefield);
    let bow = put(&mut game, P, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(sword), original));
    let aura = spawn(&mut game, P, ward, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(subject)));
    settle(&mut game);
    assert_eq!(game.object_view(sword).attached_to, None);
    assert!(!game.equipment_can_attach(game.object_ref(sword), original));
    assert!(game.equipment_can_attach(game.object_ref(bow), original));
    let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let uncolored = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    assert!(!game.can_block_pair(red, subject));
    assert!(game.can_block_pair(uncolored, subject));
    let hit = |card, preventable| DamageEvent {
        source: game.damage_source(card),
        target: Target::Card(subject),
        amount: 1,
        combat: false,
        preventable,
    };
    let protected = hit(red, true);
    let batch = [hit(red, false), hit(uncolored, true), protected];
    game.apply_damage_batch(&batch);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.objects[subject as usize].damage, 2);
    game.add_counter(subject, CounterKind::Shield, 1);
    game.apply_damage_batch(&[protected]);
    game.advance_replacements(true);
    let prevent = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(
                action,
                Action::ChooseDamagePrevention {
                    prevention: DamagePreventionKind::ProtectionColor(ChoiceColor::Red),
                    ..
                }
            )
        })
        .unwrap();
    act(&mut game, prevent);
    assert_eq!(game.state.objects[subject as usize].damage, 2);
    assert_eq!(game.counter_count(subject, CounterKind::Shield), 1);
}
