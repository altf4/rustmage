use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDrawForPlayer {
                player: PlayerSet::EventPlayer,
                skip: 3,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::UntapSource,
            Instruction::RemoveFromCombat(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn only_defender_can_choose_the_draw_and_untap_then_removes_only_the_source_from_combat() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ATTACKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player.other()));
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.attackers.len(), 2);
    assert!(declined.object_view(source).tapped);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(!game.object_view(source).tapped);
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.attackers[0].card, other);
}
