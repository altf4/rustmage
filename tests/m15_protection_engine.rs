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
