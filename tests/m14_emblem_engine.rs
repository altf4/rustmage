//! Mana abilities from command-zone sources must agree with the funding planner.
use crate::{forks::branch, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const FOUR: Mana = [0, 0, 4, 0, 0, 0];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Emblem,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed(FOUR),
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Swamp",
            ability: 0,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_command_zone_provider_adds_a_second_mana_ability_to_current_swamps() {
    let factory = Card::from_catalogue_id(10917);
    let _rules = fixture_rules::activate(&[(factory, &PROVIDER)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let land = put(&mut game, p, "Swamp", Zone::Battlefield);
        let other = put(&mut game, p, "Forest", Zone::Battlefield);
        let opposing = put(&mut game, p.other(), "Swamp", Zone::Battlefield);
        let spell = put(&mut game, p, "Accursed Spirit", Zone::Hand);
        game.state.players[p.index()].mana = [0; 6];
        let cast = Action::AnnounceCast { card: spell };
        reject(&mut game, cast.clone());
        let id = game.state.objects.len() as CardId;
        game.create_emblem(p, factory);
        assert_eq!(game.object_view(id).zone, Zone::Command);
        let grantor = game.object_ref(id);
        let grant = |source| Action::AnnounceGrantedManaTemplate {
            source,
            grantor,
            ability: 0,
            production: FOUR,
        };
        let four = grant(game.object_ref(land));
        let menu = game.legal_actions();
        assert!(menu.contains(&four), "{menu:?}");
        assert!(menu.contains(&cast));
        assert!(menu.contains(&Action::TapMana { card: land }));
        for card in [other, opposing] {
            let illegal = grant(game.object_ref(card));
            reject(&mut game, illegal);
        }
        let mut direct = game.clone();
        branch(&mut direct, four.clone());
        pay(&mut direct);
        assert_eq!(direct.state.players[p.index()].mana, FOUR);
        reject(&mut direct, Action::TapMana { card: land });
        assert!(direct.state.stack.is_empty());

        branch(&mut game, cast);
        let before = game.snapshot();
        let attempt = game.observe(p).attempt.unwrap().attempt_id;
        let revision = game.revision();
        let options = Default::default();
        let plan = game
            .plan_mana_payment(p, revision, attempt, &options)
            .unwrap();
        assert!(matches!(
            plan.status,
            AutoTapStatus::InsufficientSupportedMana | AutoTapStatus::NeedsDecision
        ));
        assert!(plan.actions.is_empty());
        assert_eq!(
            game.auto_pay_mana(p, revision, attempt, &options).unwrap(),
            plan
        );
        assert_eq!(game.snapshot(), before);
        branch(&mut game, four);
        pay(&mut game);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert!(game.object_view(land).tapped);
        assert!(!game.object_view(other).tapped);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    }
}
