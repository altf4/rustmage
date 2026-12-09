use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RESTRICTION: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 0,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedNonmanaActivationsProhibited],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_nonmana_restriction_preserves_mana_and_its_funding_projection() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &RESTRICTION)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let permanent = put(&mut game, p, "Fountainport", Zone::Battlefield);
    let ability = |action: &Action| {
        matches!(
            action,
            Action::Activate { card, ability: 2, .. }
                | Action::AnnounceActivate { card, ability: 2, .. }
                | Action::BeginActivate { card, ability: 2, .. }
                if *card == permanent
        )
    };
    let initial = game
        .legal_actions()
        .into_iter()
        .find(ability)
        .expect("land ability");
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(permanent)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(permanent))
    );
    reject(&mut game, initial);
    assert!(!game.legal_actions().iter().any(ability));

    let artifact = put(&mut game, p, "Fountainport Bell", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: artifact });
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == permanent),
    );
    pay(&mut game);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert!(game.on_battlefield(artifact));
    assert!(game.object_view(permanent).tapped);

    game.move_object(aura, Zone::Graveyard);
    game.state.objects[permanent as usize].tapped = false;
    game.state.players[p.index()].mana = [8; 6];
    assert!(game.legal_actions().iter().any(ability));
}
