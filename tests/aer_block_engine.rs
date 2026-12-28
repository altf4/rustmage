//! Blocker-side restrictions and once-per-blocker trigger timing.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBlockArtifactCreatures,
            StaticAbilityFragment::CanBlockTwoAttackers,
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_blocker_rejects_artifact_attackers_and_triggers_once_for_two_legal_blocks() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let definition = Card::from_name("Serra Angel").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &BLOCKER)]);
    let mut game = scenario(attacker);
    let artifact = put(&mut game, attacker, "Ornithopter", Zone::Battlefield);
    let ground = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let blocker = spawn(&mut game, defender, definition, Zone::Battlefield);

    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    for card in [artifact, ground, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::Block {
            attacker: artifact,
            blocker,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: ground,
            blocker,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: other,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(
        game.state.players[defender.index()]
            .player_counters
            .get(PlayerCounterKind::Energy),
        1
    );
}
