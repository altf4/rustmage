//! A living provider grants each qualifying card in its controller's graveyard
//! an activated ability with the recipient as its source.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 1, 0, 0],
    })],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GraveyardArtifactActivation(0)],
    }],
    ..CardRules::EMPTY
};

fn grant(game: &Game, recipient: CardId, provider: CardId) -> Action {
    Action::AnnounceGraveyardGrant {
        source: game.object_ref(recipient),
        grantor: game.object_ref(provider),
        ability: 0,
    }
}

#[test]
fn a_live_graveyard_activation_honors_zone_owner_ability_removal_and_grantor_identity() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANTOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let prism = put(&mut game, player, "Prophetic Prism", Zone::Graveyard);
    let enemy = put(
        &mut game,
        player.other(),
        "Prophetic Prism",
        Zone::Graveyard,
    );
    let on_field = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    for wrong in [enemy, on_field, creature] {
        let action = grant(&game, wrong, first);
        reject(&mut game, action);
    }

    let from_first = grant(&game, prism, first);
    let from_second = grant(&game, prism, second);
    let mut missing_color = game.clone();
    missing_color.state.players[player.index()].mana = [0, 0, 1, 0, 0, 8];
    reject(&mut missing_color, from_first.clone());
    let first_ref = game.object_ref(first);
    game.remove_abilities_exact(
        &[first_ref],
        first_ref,
        player,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut game, from_first);
    let remaining = game.object_view(prism).abilities.unwrap().grants;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].grantor, game.object_ref(second));

    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(second), player.other(), None);
    reject(&mut stolen, from_second.clone());
    let mut stale = game.clone();
    stale.move_object(second, Zone::Hand);
    stale.move_object(second, Zone::Battlefield);
    reject(&mut stale, from_second.clone());

    game.state.players[player.index()].mana = [0, 0, 1, 1, 0, 1];
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == from_second)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, from_second.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, from_second);
    drop(game);
    pay(&mut indexed);
    assert_eq!(indexed.state.players[player.index()].mana, [0; 6]);
    indexed.move_object(second, Zone::Graveyard);
    settle(&mut indexed);
    let view = indexed.object_view(prism);
    assert_eq!(view.zone, Zone::Battlefield);
    assert!(view.exile_on_exit);
    assert_eq!(view.controller, player);
    assert_eq!(indexed.state.delayed_returns.as_ref().unwrap().len(), 1);
}
