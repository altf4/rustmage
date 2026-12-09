//! A dealer's current controller or last known controller may pay and draw.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayDamageDealerLife { amount: 1, skip: 1 },
            Instruction::Draw(PlayerSet::EventPlayer, 1),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn two_dealers_produce_distinct_optional_draws_and_a_departed_dealer_uses_lki() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let events = [
        (first, opponent, true),
        (second, opponent, true),
        (second, opponent, false),
        (first, player, true),
    ]
    .map(|(source, recipient, combat)| DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(recipient),
        amount: 1,
        preventable: true,
        combat,
    });
    game.apply_damage_batch(&events);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    let dealer = game
        .state
        .stack
        .last()
        .unwrap()
        .damage_event
        .unwrap()
        .dealer
        .unwrap();
    game.record_control(dealer, opponent, None);
    let mut departed = game.clone();
    departed.move_object(dealer.card, Zone::Graveyard);
    for branch in [&mut game, &mut departed] {
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(
            branch.state.pending,
            Pending::ResolutionLife { player: opponent }
        );
        let previous = branch.state.players[opponent.index()].life;
        act(branch, Action::PayResolutionLife);
        assert_eq!(branch.state.players[opponent.index()].life, previous - 1);
        assert_eq!(
            branch.state.players[opponent.index()].cards_drawn_this_turn,
            1
        );
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(branch.state.pending, Pending::ResolutionLife { player });
        act(branch, Action::DeclineResolutionLife);
        settle(branch);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
    }
}
