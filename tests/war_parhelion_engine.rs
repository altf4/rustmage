use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ANGEL: Card = Card::from_catalogue_id(5569);
const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: ANGEL,
            amount: AmountValue::Fixed(2),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn angel_tokens_enter_untapped_and_choose_their_own_combat_defenders() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let walker = put(
            &mut game,
            opponent,
            "Mu Yanling, Sky Dancer",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let first = Action::ChooseMobilizeDefender {
            defender: CombatDefender::Planeswalker(game.object_ref(walker)),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &first)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut branch = game.clone();
        branch
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut game, first);
        assert_eq!(branch.snapshot(), game.snapshot());
        act(
            &mut game,
            Action::ChooseMobilizeDefender {
                defender: CombatDefender::Player(opponent),
            },
        );
        let attackers: Vec<_> = game
            .state
            .attackers
            .iter()
            .filter(|attacker| game.object_view(attacker.card).card == ANGEL)
            .collect();
        assert_eq!(attackers.len(), 2);
        let destinations = [
            CombatDefender::Planeswalker(game.object_ref(walker)),
            CombatDefender::Player(opponent),
        ];
        for (attacker, defender) in attackers.into_iter().zip(destinations) {
            let token = game.object_view(attacker.card);
            assert!(!token.tapped);
            assert!(token.is_token());
            assert_eq!(attacker.defender, Some(defender));
        }
        branch.restore(&checkpoint).unwrap();
        assert_eq!(branch.snapshot(), checkpoint);
    }
}
