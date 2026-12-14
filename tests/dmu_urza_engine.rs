//! Public reveal and source-independent planeswalker activation permission.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const REVEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfLibraryNotEmpty { skip: 1 },
            Instruction::RevealTopMoveIf(LibrarySelectionFilter::Kinds(64)),
        ],
    }],
    ..CardRules::EMPTY
};
const EXTRA: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AllowControlledPlaneswalkerLoyaltyTwiceThisTurn],
    }],
    ..REVEAL
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn voluntary_reveal_is_public_and_matching_cards_move_without_drawing() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &REVEAL)]);
    for player in [Player::P0, Player::P1] {
        for (name, destination) in [
            ("Forest", Zone::Library),
            ("Kaito, Cunning Infiltrator", Zone::Hand),
        ] {
            let mut game = scenario(player);
            let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
            let top = put(&mut game, player, name, Zone::Library);
            cast(&mut game, source, None);
            for _ in 0..4 {
                act(&mut game, Action::Pass);
            }
            let opponent = player.other();
            assert!(game.observe(opponent).last_library_reveal.is_none());
            let mut declined = game.clone();
            act(&mut declined, Action::ChooseOptional { accept: false });
            assert!(declined.observe(opponent).last_library_reveal.is_none());
            assert_eq!(declined.object_view(top).zone, Zone::Library);
            act(&mut game, Action::ChooseOptional { accept: true });
            let view = game.observe(opponent).last_library_reveal.unwrap();
            assert_eq!(view.revealed.object, RevealedLibraryCard::FACE_ONLY);
            assert_eq!(view.revealed.card, game.object_view(top).card);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            assert_eq!(game.object_view(top).zone, destination);
        }
    }
}

fn loyalty(card: CardId) -> Action {
    Action::Activate {
        card,
        ability: 0,
        target: None,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn loyalty_limit_is_live_for_the_player_and_expires_in_cleanup() {
    let kaito = Card::from_name("Kaito, Cunning Infiltrator").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXTRA), (kaito, &WALKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = spawn(&mut game, player, kaito, Zone::Battlefield);
    game.add_counter(first, CounterKind::Loyalty, 4);
    act(&mut game, loyalty(first));
    settle(&mut game);
    reject(&mut game, loyalty(first));

    let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    act(&mut game, loyalty(first));
    settle(&mut game);
    reject(&mut game, loyalty(first));
    game.move_object(first, Zone::Graveyard);

    let later = spawn(&mut game, player, kaito, Zone::Battlefield);
    game.add_counter(later, CounterKind::Loyalty, 4);
    act(&mut game, loyalty(later));
    settle(&mut game);
    assert!(game.legal_actions().contains(&loyalty(later)));

    let mut after_cleanup = game.clone();
    after_cleanup.finish_cleanup();
    after_cleanup.state.active = player;
    after_cleanup.state.priority = player;
    after_cleanup.state.step = Step::Main1;
    after_cleanup.state.pending = Pending::Priority;
    act(&mut after_cleanup, loyalty(later));
    settle(&mut after_cleanup);
    reject(&mut after_cleanup, loyalty(later));
}
