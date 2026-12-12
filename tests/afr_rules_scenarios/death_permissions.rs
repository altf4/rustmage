use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRAVE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfGraveyardCastIf(
            StatValue::CreatureNotNamedDiedThisTurn("Grizzly Bears"),
        )],
    }],
    ..CardRules::EMPTY
};
const RESTRICTED: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        self_cast_guard: StepGuard::CreatureDied,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FREE_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Creature)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_different_effective_name_uses_public_battlefield_history_even_after_the_token_leaves() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE)]);
    for owner in [Player::P0, Player::P1] {
        let mut game = scenario(owner);
        let spell = put(&mut game, owner, "Grizzly Bears", Zone::Hand);
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceCast { card: spell })
        );
        let before = put(&mut game, owner.other(), "Grizzly Bears", Zone::Battlefield);
        game.move_object(before, Zone::Graveyard);
        game.move_object(spell, Zone::Graveyard);
        reject(&mut game, Action::AnnounceCast { card: spell });
        assert_eq!(
            game.observe(owner).names_shared_by_dead_creatures,
            ["Grizzly Bears"]
        );

        // The physical definition is identical. Its copiable name at death is different.
        let token = game.state.objects.len() as CardId;
        game.stage_copy_creation(
            owner.other(),
            CopyRecipe {
                overrides: Some(CopyOverrides {
                    name: Some("Bear Cub"),
                    ..CopyOverrides::NONE
                }),
                ..CopyRecipe::new(Card::GrizzlyBears)
            },
            1,
        );
        assert!(!game.advance_entries());
        assert!(game.object_view(token).is_token());
        let removal = put(&mut game, owner, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(token)));
        settle(&mut game);
        assert_ne!(game.object_view(token).zone, Zone::Graveyard);
        assert_eq!(game.observe(owner.other()).creatures_died_this_turn, 2);
        assert!(
            game.observe(owner)
                .names_shared_by_dead_creatures
                .is_empty()
        );
        let mut next_turn = game.clone();
        next_turn.begin_turn();
        assert!(!next_turn.has_graveyard_cast(owner, spell, GraveyardCastKind::Cast));
        act(&mut game, Action::AnnounceCast { card: spell });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn a_cast_restriction_applies_to_hand_and_to_immediate_free_cast_offers() {
    let sailor = Card::from_name("Spectral Sailor").unwrap();
    let _fixture = fixture_rules::activate(&[(sailor, &RESTRICTED), (Card::Shock, &FREE_OFFER)]);
    for died in [false, true] {
        let owner = Player::P0;
        let mut game = scenario(owner);
        let restricted = spawn(&mut game, owner, sailor, Zone::Hand);
        put(&mut game, owner, "Grizzly Bears", Zone::Hand);
        let victim = put(&mut game, owner.other(), "Hill Giant", Zone::Battlefield);
        game.move_object(victim, if died { Zone::Graveyard } else { Zone::Exile });
        let normal = Action::AnnounceCast { card: restricted };
        assert_eq!(game.legal_actions().contains(&normal), died);
        if !died {
            reject(&mut game, normal);
        }
        let offer = put(&mut game, owner, "Shock", Zone::Hand);
        cast(&mut game, offer, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let action = Action::CastFreeDuringResolution {
            object: game.object_ref(restricted),
            face: CastFace::Normal,
        };
        assert_eq!(game.legal_actions().contains(&action), died);
        if died {
            act(&mut game, action);
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
        } else {
            reject(&mut game, action);
        }
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(restricted).zone,
            if died { Zone::Battlefield } else { Zone::Hand }
        );
    }
}
