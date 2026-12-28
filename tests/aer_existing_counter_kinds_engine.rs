//! A targeted combat trigger places one counter of every currently existing kind.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const PLUNDERER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            TargetRule::Player {
                opponent_only: false,
            },
        ]))),
        program: &[Instruction::ChooseTargetExistingCounterKindToPut],
    }],
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CountersPlacedOnRecipientByYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Proliferated(CastRelation::You),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 10)],
        },
    ],
    ..CardRules::EMPTY
};

fn fixtures() -> [(Card, &'static CardRules); 2] {
    [
        (Card::GrizzlyBears, &PLUNDERER),
        (Card::from_name("Arcane Signet").unwrap(), &OBSERVER),
    ]
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat did not reach the expected decision");
}

fn attack_player(game: &mut Game, source: CardId, target: Target) -> Action {
    advance(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    let choose_target = Action::ChooseTarget { target };
    advance(game, |game| game.legal_actions().contains(&choose_target));
    choose_target
}

#[test]
fn combat_trigger_gives_one_of_each_permanent_counter_kind_in_one_event() {
    let _fixture = fixture_rules::activate(&fixtures());
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
    game.add_counter(target, CounterKind::PlusOne, 2);
    game.add_counter(target, CounterKind::Charge, 4);
    put(&mut game, player, "Arcane Signet", Zone::Battlefield);
    let choose_target = attack_player(&mut game, attacker, Target::Card(target));
    act(&mut game, choose_target);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(target, CounterKind::Charge), 5);
    assert_eq!(game.counter_count(target, CounterKind::Loyalty), 0);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}
