//! A graveyard-origin observer cares about the card's owner independently of its new controller.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersFromYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::AttachSourceTo(AttachmentRecipient::Entering),
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn one_optional_attachment_per_returned_creature_in_a_simultaneous_mixed_control_batch() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &WATCHER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let mine = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let stolen = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let artifact = put(&mut game, player, "Short Bow", Zone::Graveyard);
    let from_hand = put(&mut game, player, "Bear Cub", Zone::Hand);
    // The noncreature is under the opponent's control, so it does not
    // duplicate the original Equipment's triggers for our graveyard.
    let moves = [
        (mine, player),
        (stolen, opponent),
        (theirs, player),
        (artifact, opponent),
        (from_hand, player),
    ]
    .map(|(card, controller)| {
        let mut movement = game.entry_move(card, Zone::Battlefield, false);
        movement.controller = controller;
        movement
    });
    game.stage_entries(Vec::from(moves), None);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let own_triggers = game
        .state
        .stack
        .iter()
        .filter(|item| item.source.unwrap().id == bow)
        .collect::<Vec<_>>();
    assert_eq!(own_triggers.len(), 2);
    for id in [mine, stolen] {
        assert!(
            own_triggers
                .iter()
                .any(|item| item.entering_object == Some(game.object_ref(id)))
        );
    }
    while let Some(packet) = game.state.stack.last() {
        let attach = packet.source.unwrap().id == bow
            && packet.entering_object == Some(game.object_ref(stolen));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::ChooseOptional { accept: attach });
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(bow).attached_to,
        Some(game.object_ref(stolen))
    );
    assert_eq!(game.object_view(stolen).controller, opponent);
}
