//! Terminal restrictions granted to a bearer use its effective abilities and controller.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRANTED: Keywords = Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN;
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &ActivatedAbility::reconfigure(ManaCost::ZERO),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(GRANTED)],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: GRANTED,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BLANK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

fn reattach(game: &mut Game, equipment: CardId, creature: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn equipped_loss_protection_moves_between_bearers_and_changes_with_control_and_ability_loss() {
    let player = Player::P1;
    let card = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(card, &EQUIPMENT), (Card::Shock, &BLANK)]);
    let mut game = scenario(player);
    let equipment = spawn(&mut game, player, card, Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(!game.cant_lose_game(player));
    reattach(&mut game, equipment, first);
    game.state.players[player.index()].life = 0;
    game.state_based_actions();
    assert_eq!(game.outcome(), None);
    reattach(&mut game, equipment, second);
    assert!(!game.keywords(first).contains(GRANTED));
    assert!(game.keywords(second).contains(GRANTED));
    game.try_win_game(player.other());
    assert_eq!(game.outcome(), None);

    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(second), player.other());
    assert!(stolen.cant_lose_game(player.other()));
    assert!(!stolen.cant_lose_game(player));
    stolen.state_based_actions();
    assert_eq!(stolen.outcome(), Some(Outcome::Winner(player.other())));

    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player.other())));
}
