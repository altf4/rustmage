use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const PLAYER_WARD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayerHexproof],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::PreventCreatureDamageToController(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn player_ward_prevents_creature_damage_from_either_side_but_only_to_its_controller() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PLAYER_WARD)]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(opponent);
    put(&mut game, controller, "Mind Stone", Zone::Battlefield);
    let own = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, opponent, "Shock", Zone::Hand);
    let walker = put(
        &mut game,
        controller,
        "Jace, Wielder of Mysteries",
        Zone::Battlefield,
    );

    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(controller),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);

    let previously_creature = game.damage_source(enemy);
    game.move_object(enemy, Zone::Graveyard);
    let hits = [
        (game.damage_source(own), Target::Player(controller), true),
        (previously_creature, Target::Player(controller), false),
        (game.damage_source(spell), Target::Player(controller), false),
        (game.damage_source(own), Target::Player(opponent), false),
        (game.damage_source(own), Target::Card(walker), false),
    ]
    .map(|(source, target, combat)| DamageEvent {
        source,
        target,
        combat,
        preventable: true,
        amount: 2,
    });
    game.apply_damage_batch(&hits);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.players[controller.index()].life, 16);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 0);
}
