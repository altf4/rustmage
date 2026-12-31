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
            StaticAbilityFragment::BlockAdditionalAttackers(Some(1)),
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
        game.state.players[defender.index()].player_counter(PlayerCounterKind::Energy),
        1
    );
}

#[test]
fn an_attachment_restricts_which_attackers_its_exact_bearer_can_block() {
    const FLYING_ONLY: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
        aura: Some(AuraSpec::CREATURE),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
                StaticAbilityFragment::AttachedCanBlockOnlyFlying,
            ],
        }],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Holy Strength").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &FLYING_ONLY)]);
    let attacker = Player::P0;
    let defender = attacker.other();

    for move_aura in [false, true] {
        let mut game = scenario(defender);
        let first = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
        let ground = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        let flying = put(&mut game, attacker, "Ornithopter", Zone::Battlefield);
        let aura = spawn(&mut game, defender, definition, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(first)));
        settle(&mut game);
        let (bearer, unenchanted) = if move_aura {
            let move_spell = put(&mut game, defender, "Aura Finesse", Zone::Hand);
            announce(
                &mut game,
                move_spell,
                &[Target::Card(aura), Target::Card(second)],
            );
            settle(&mut game);
            (second, first)
        } else {
            (first, second)
        };
        let source = game.object_ref(aura);
        let exact = game.object_ref(bearer);
        assert_eq!(game.object_view(aura).attached_to, Some(exact));

        game.state.active = attacker;
        game.state.priority = attacker;
        for _ in 0..16 {
            if game.state.pending == Pending::Attackers {
                break;
            }
            act(&mut game, Action::Pass);
        }
        for card in [ground, flying] {
            act(&mut game, Action::Attack { card });
        }
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let restricted = Action::Block {
            attacker: ground,
            blocker: bearer,
        };
        let permitted = Action::Block {
            attacker: flying,
            blocker: bearer,
        };
        reject(&mut game, restricted.clone());
        assert!(game.legal_actions().contains(&permitted));
        assert!(game.legal_actions().contains(&Action::Block {
            attacker: ground,
            blocker: unenchanted,
        }));

        game.remove_abilities_exact(&[exact], source, defender, AnimationDuration::EndOfTurn);
        assert!(!game.keywords(bearer).contains(Keywords::FLYING));
        reject(&mut game, restricted.clone());
        reject(&mut game, permitted);
        game.move_object(aura, Zone::Graveyard);
        act(&mut game, restricted);
    }
}
