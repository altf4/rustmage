use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const CYCLING_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastCyclingSpellsFromGraveyard],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileControllerGraveyardCyclingCards),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn cycling_graveyard_cast_is_immediately_legal_and_the_spell_exiles_on_resolution() {
    let player = Player::P0;
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = rustmage_core::cards::fixture_rules::activate(&[(artifact, &CYCLING_ARTIFACT)]);
    let mut game = scenario(player);
    spawn(&mut game, player, artifact, Zone::Battlefield);
    let cycling = put(&mut game, player, "Djeru's Renunciation", Zone::Hand);
    let land = put(&mut game, player, "Desert of the Mindful", Zone::Graveyard);
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceActivate { card, .. } if *card == cycling),
    );
    pay(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    assert!(
        !game
            .legal_actions()
            .contains(&Action::PlayLand { card: land })
    );
    act(&mut game, Action::AnnounceCast { card: cycling });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Exile);
}
