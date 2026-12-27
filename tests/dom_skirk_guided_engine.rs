//! An exact manual mana sacrifice during a triggered guided payment.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

use super::dom_black_red_engine::GOBLIN_MANA;

const ONE_MANA_WARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 1,
            },
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn exact_goblin_sacrifice_supplies_a_guided_ward_payment() {
    let goblin = Card::from_name("Goblin Motivator").unwrap();
    let bearer = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(goblin, &GOBLIN_MANA), (bearer, &ONE_MANA_WARD)]);
    let player = Player::P0;
    const RED: Mana = [0, 0, 0, 1, 0, 0];
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, goblin, Zone::Battlefield);
    let fodder = put(&mut game, player, "Goblin Instigator", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Goblin Instigator",
        Zone::Battlefield,
    );
    let reserve = put(&mut game, player, "Mountain", Zone::Battlefield);
    let protected = spawn(&mut game, player.other(), bearer, Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = RED;
    cast(&mut game, spell, Some(Target::Card(protected)));
    for _ in 0..12 {
        if matches!(game.state.pending, Pending::ResolutionMana { player: actor } if actor == player)
        {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishTargets
            )
        });
    }
    assert_eq!(game.state.pending, Pending::ResolutionMana { player });
    if game.legal_actions().contains(&Action::ConfirmStackPayments) {
        act(&mut game, Action::ConfirmStackPayments);
    }
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    let source = game.object_ref(provider);
    let foreign = game.object_ref(foreign);
    let sacrifice = game.object_ref(fodder);
    let start = |sacrifice| Action::AnnounceManaWithSacrifice {
        source,
        ability: 0,
        sacrifice,
    };
    reject(&mut game, start(foreign));
    act(&mut game, start(sacrifice));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }

    assert_eq!(game.state.pending, Pending::ResolutionMana { player });
    assert_eq!(game.state.players[player.index()].mana, RED);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(game.object_view(provider).zone, Zone::Battlefield);
    assert!(!game.object_view(reserve).tapped);
    act(&mut game, Action::PayResolutionMana { payment: RED });
    settle(&mut game);
    assert_eq!(game.object_view(protected).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert!(!game.object_view(reserve).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
