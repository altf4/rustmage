use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

const CAST_SEQUENCE_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellTaxPerPriorCast],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_live_cast_tax_counts_completed_prior_spells_on_each_seat() {
    let sphere = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(sphere, &CAST_SEQUENCE_TAX)]);
    let mut game = scenario(P);

    for name in ["Grizzly Bears", "Hill Giant"] {
        let spell = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    let provider = spawn(&mut game, P, sphere, Zone::Hand);
    cast(&mut game, provider, None);
    settle(&mut game);

    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    let instant = put(&mut game, P.other(), "Shock", Zone::Hand);
    let creature_definition = game.object_view(creature).card;
    let instant_definition = game.object_view(instant).card;
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 3);
    assert_eq!(
        game.spell_generic_tax(P.other(), instant, instant_definition),
        0
    );

    let second_provider = spawn(&mut game, P.other(), sphere, Zone::Battlefield);
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 6);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 6];
    reject(&mut game, Action::AnnounceCast { card: creature });
    game.state.players[P.index()].mana[5] = 7;
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: creature })
    );

    let mut departure = game.clone();
    departure.move_object(second_provider, Zone::Graveyard);
    assert_eq!(
        departure.spell_generic_tax(P, creature, creature_definition),
        3
    );
    departure.begin_step(Step::Cleanup);
    departure.finish_cleanup();
    assert_eq!(
        departure.spell_generic_tax(P, creature, creature_definition),
        0
    );

    act(&mut game, Action::Pass);
    cast(&mut game, instant, Some(Target::Player(P)));
    settle(&mut game);
    let other_spell = put(&mut game, P.other(), "Shock", Zone::Hand);
    assert_eq!(
        game.spell_generic_tax(P.other(), other_spell, instant_definition),
        2
    );
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 6);
}
