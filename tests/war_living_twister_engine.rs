//! Mandatory untargeted return uses current tap state and permanent controller.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RETURN_LAND: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnTappedPermanentToHand,
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 2,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
    amount: 1,
    optional_skip: None,
};

const TWISTER: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[RETURN_LAND],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn tapped_land_return_chooses_at_resolution_and_returns_borrowed_land_to_its_owner() {
    let source = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(source, &TWISTER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, source, Zone::Battlefield);
        let borrowed = put(&mut game, opponent, "Island", Zone::Battlefield);
        let owned = put(&mut game, player, "Forest", Zone::Battlefield);
        let untapped = put(&mut game, player, "Plains", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Mountain", Zone::Battlefield);
        let artifact = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        game.tap_objects_as(opponent, &[enemy]);
        game.tap_objects_as(player, &[artifact]);
        game.record_control(game.object_ref(borrowed), player, None);

        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        assert!(matches!(game.state.pending, Pending::PayCosts { .. }));
        pay(&mut game);
        let mut empty = game.clone();
        settle(&mut empty);
        assert!(empty.state.stack.is_empty());
        assert_eq!(empty.state.pending, Pending::Priority);
        for land in [borrowed, owned, untapped, enemy] {
            assert!(empty.on_battlefield(land));
        }

        for land in [borrowed, owned] {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == land
                )
            });
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.semantic_actor(), Some(player));
        let borrowed_ref = game.object_ref(borrowed);
        let owned_ref = game.object_ref(owned);
        for viewer in [player, opponent] {
            let mut choice = game.observe(viewer).effect_choice.unwrap();
            assert!(!choice.optional);
            assert_eq!(choice.required[player.index()], 1);
            choice.candidates.sort_unstable();
            let mut expected = [borrowed_ref, owned_ref];
            expected.sort_unstable();
            assert_eq!(choice.candidates, expected);
        }
        reject(&mut game, Action::ChooseOptional { accept: false });
        for excluded in [untapped, enemy, artifact] {
            let object = game.object_ref(excluded);
            reject(&mut game, Action::ChooseEffectObject { object });
        }

        let action = Action::ChooseEffectObject {
            object: borrowed_ref,
        };
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
        assert_eq!(game.object_view(borrowed).owner, opponent);
        assert_eq!(game.object_view(borrowed).controller, opponent);
        assert!(game.on_battlefield(owned));

        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
    }
}
