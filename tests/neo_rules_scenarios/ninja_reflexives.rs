use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HIT_PLAYER: TriggerCondition = TriggerCondition::PlayerDamaged {
    subject: DamageSubject::Source,
    combat_only: true,
    opponent_only: false,
    one_or_more: false,
};

const COUNTER_NINJA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: HIT_PLAYER,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Menace,
                    amount: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::RevealDamagedPlayerHandExileNonland],
        },
    ],
    ..CardRules::EMPTY
};

const DISCARD_NINJA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: HIT_PLAYER,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        nonland: false,
                        other: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        keywords: Keywords::NONE,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::DamagedPlayerPermanent { kinds: 1 | 64 }),
            program: &[Instruction::Destroy],
        },
    ],
    ..CardRules::EMPTY
};

fn hit(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    for _ in 0..12 {
        if !game.state.stack.is_empty() {
            return;
        }
        if matches!(game.state.pending, Pending::Blockers) {
            act(game, Action::FinishBlockers)
        } else {
            act(game, Action::Pass)
        }
    }
    panic!("combat-damage trigger did not reach the stack");
}
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn counter_paid_on_the_damaging_ninja_creates_a_separate_untargeted_hand_exile_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &COUNTER_NINJA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(source, CounterKind::Menace, 1);
    game.add_counter(source, CounterKind::Flying, 1);
    let spell = put(&mut game, player.other(), "Quick Study", Zone::Hand);
    let land = put(&mut game, player.other(), "Island", Zone::Hand);
    let own = put(&mut game, player, "Shock", Zone::Hand);
    hit(&mut game, source);
    let mut stale = game.clone();
    stale.move_object(source, Zone::Hand);
    stale.move_object(source, Zone::Battlefield);
    stale.add_counter(source, CounterKind::Menace, 1);
    pass_pair(&mut stale);
    assert!(stale.state.stack.is_empty());
    assert_eq!(stale.counter_count(source, CounterKind::Menace), 1);
    pass_pair(&mut game);
    let decline = Action::ChooseOptional { accept: false };
    let mut declined = game.clone();
    act(&mut declined, decline);
    assert!(declined.state.stack.is_empty());
    assert_eq!(declined.counter_count(source, CounterKind::Menace), 1);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(source, CounterKind::Menace), 0);
    assert_eq!(game.counter_count(source, CounterKind::Flying), 1);
    let trigger = game.state.stack.last().unwrap();
    assert!(matches!(
        trigger.kind,
        StackKind::TriggeredAbility { ability: 1 }
    ));
    assert!(trigger.targets.is_empty());
    game.move_object(source, Zone::Graveyard);
    pass_pair(&mut game);
    let action = |object| Action::ChooseHandCard {
        object: Some(object),
    };
    let choice = action(game.object_ref(spell));
    for forbidden in [land, own] {
        let invalid = action(game.object_ref(forbidden));
        reject(&mut game, invalid);
    }
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let mut sibling = game.clone();
    act(&mut game, choice);
    sibling.apply_index(player, revision, index).unwrap();
    assert_eq!(sibling.snapshot(), game.snapshot());
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
}

#[test]
fn a_single_creature_discard_targets_only_the_damaged_players_permanent_on_a_new_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DISCARD_NINJA)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let cost = put(&mut game, player, "Bear Cub", Zone::Hand);
    let noncreature = put(&mut game, player, "Shock", Zone::Hand);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    hit(&mut game, source);
    pass_pair(&mut game);
    reject(&mut game, Action::Discard { card: noncreature });
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert!(declined.state.stack.is_empty());
    assert_eq!(declined.object_view(cost).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: cost });
    assert_eq!(game.object_view(cost).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::TriggeredAbility { ability: 1 }
    ));
    let mut absent = game.clone();
    absent.move_object(target, Zone::Hand);
    settle(&mut absent);
    assert_eq!(absent.object_view(target).zone, Zone::Hand);
    assert_eq!(absent.object_view(cost).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}
