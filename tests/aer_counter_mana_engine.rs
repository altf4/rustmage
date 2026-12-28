//! An exact creature receives one mana ability while it bears any counter.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCounteredCreatureTapMana {
            counter: CounterKind::PlusOne,
            production: ManaProduction::Fixed(GREEN),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_named_counter_grants_one_mana_ability_in_live_and_projected_payment() {
    let definition = Card::from_name("Candy Trail").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &PROVIDER)]);
    for actor in [Player::P0, Player::P1] {
        let mut game = scenario(actor);
        let grantor = spawn(&mut game, actor, definition, Zone::Battlefield);
        let creature = put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, actor.other(), "Hill Giant", Zone::Battlefield);
        let land = spawn(&mut game, actor, Card::Forest, Zone::Battlefield);
        let spell = put(&mut game, actor, "Bear Cub", Zone::Hand);
        game.state.players[actor.index()].mana = [0; 6];
        game.add_counter(enemy, CounterKind::PlusOne, 1);
        game.add_counter(grantor, CounterKind::Shield, 1);
        let announce = Action::AnnounceCast { card: spell };
        reject(&mut game, announce.clone());

        game.add_counter(creature, CounterKind::Shield, 1);
        assert!(game.legal_actions().contains(&announce));
        game.add_counter(creature, CounterKind::Stun, 1);
        let mut absent = game.clone();
        absent.move_object(grantor, Zone::Graveyard);
        reject(&mut absent, announce.clone());
        act(&mut game, announce);
        let options = game.legal_actions();
        let matching: Vec<_> = options
            .iter()
            .enumerate()
            .filter(|(_, action)| {
                matches!(action, Action::TapGrantedMana { card, production, .. } | Action::AnnounceGrantedMana { card, production, .. } if *card == creature && *production == GREEN)
            })
            .collect();
        assert_eq!(matching.len(), 1);
        let (index, action) = matching[0];
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.legal_actions(), options);
        assert!(game.object_view(creature).tapped);
        act(&mut game, Action::TapMana { card: land });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    }
}
