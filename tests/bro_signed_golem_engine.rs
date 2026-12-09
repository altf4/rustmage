use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5326);
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenSizedFromSourcePower {
            token: TOKEN,
            multiplier: 3,
            keywords: Keywords::HASTE,
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_golem_uses_signed_departure_power_and_gives_each_actual_copy_temporary_haste() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    for _ in 0..4 {
        put(&mut game, player, "Anthem of Champions", Zone::Battlefield);
    }
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[source as usize].growth.power = -7;
    assert_eq!(game.object_view(source).power, -1);
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
    );
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    assert_eq!(game.object_view(source).power, 6);
    settle(&mut game);
    let created: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(created.len(), 2);
    for &id in &created {
        let recipe = game.copiable_recipe(game.object_ref(id));
        assert_eq!(
            recipe.copiable_base(),
            Some(Stats {
                power: -3,
                toughness: -3
            })
        );
        assert!(!recipe.intrinsic_keywords().contains(Keywords::HASTE));
        assert_eq!(stats(&game, id), (1, 1));
        assert!(game.object_view(id).keywords.contains(Keywords::HASTE));
    }
    game.finish_cleanup();
    for id in created {
        assert!(!game.object_view(id).keywords.contains(Keywords::HASTE));
    }
}
