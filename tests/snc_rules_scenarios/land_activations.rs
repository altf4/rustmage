use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TREASURE: Card = Card::from_catalogue_id(5302);
const GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledLandActivation(0)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: TREASURE,
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn granted_nonmana_activation_uses_the_land_and_survives_grantor_departure() {
    let definition = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GRANT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let other_land = put(&mut game, player, "Plains", Zone::Battlefield);
    let enemy_land = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let grantor = game.object_ref(artifact);
    let action = |game: &Game, recipient| Action::AnnounceLandGrant {
        source: game.object_ref(recipient),
        grantor,
        ability: 0,
    };
    for invalid in [enemy_land, artifact] {
        let invalid = action(&game, invalid);
        reject(&mut game, invalid);
    }
    let activate = action(&game, land);
    act(&mut game, activate);
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(artifact).tapped);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        game.object_ref(land)
    );
    assert!(
        !game
            .state
            .objects
            .iter()
            .any(|object| object.card == TREASURE)
    );

    game.move_object(artifact, Zone::Graveyard);
    settle(&mut game);
    let treasure = game
        .state
        .objects
        .iter()
        .find(|object| object.card == TREASURE)
        .expect("the paid land ability created its token");
    assert_eq!(
        (treasure.zone, treasure.controller),
        (Zone::Battlefield, player)
    );
    let stale_grant = action(&game, other_land);
    reject(&mut game, stale_grant);
}

#[test]
fn in_place_copy_acquires_and_loses_the_land_grant() {
    let definition = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GRANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let copier = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let grantor = game.object_ref(copier);
    let activate = Action::AnnounceLandGrant {
        source: game.object_ref(land),
        grantor,
        ability: 0,
    };
    reject(&mut game, activate.clone());
    game.apply_temporary_copy(
        grantor,
        CopyRecipe::new(definition),
        CopyDeadline::EndOfTurn,
    );
    assert!(game.legal_actions().contains(&activate));
    game.finish_cleanup();
    reject(&mut game, activate);
}
