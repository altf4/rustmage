//! The combat scheduler and the decision controller follow actual phase boundaries.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PLAYER: TargetPlan = one(TargetRule::PLAYER);
const COMBAT_CONTROL: CardRules = CardRules {
    effect: Effect::Spell(PLAYER, &[Instruction::ControlTargetPlayerNextCombat]),
    ..CardRules::EMPTY
};
const TURN_CONTROL: CardRules = CardRules {
    effect: Effect::Spell(PLAYER, &[Instruction::ControlTargetPlayerNextTurn]),
    ..CardRules::EMPTY
};
const TURN_CONTROL_WITH_FOLLOW_UP: CardRules = CardRules {
    effect: Effect::Spell(
        PLAYER,
        &[Instruction::ControlTargetPlayerNextTurnWithFollowUp],
    ),
    ..CardRules::EMPTY
};
const EXTRA_TURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExtraTurn {
            power_up_prohibited: false,
        }],
    ),
    ..CardRules::EMPTY
};
const SKIP_TURN: CardRules = CardRules {
    effect: Effect::Spell(PLAYER, &[Instruction::FlipCoinsSkipTurns { coins: 1 }]),
    ..CardRules::EMPTY
};
const LAND_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_LANDS,
                predicates: &[],
                effect: BattlefieldGroupEffect::UNTAP,
            },
            Instruction::AdditionalLandCreatureCombat,
        ],
    ),
    ..CardRules::EMPTY
};
const ORDINARY_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::AdditionalCombat]),
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(2)),
        &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn reach(game: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..112 {
        if stop(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat phase checkpoint not reached");
}

fn priority(game: &Game, player: Player, step: Step) -> bool {
    game.state.active == player
        && game.state.step == step
        && game.state.pending == Pending::Priority
}

fn can_see(game: &Game, viewer: Player, card: CardId) -> bool {
    game.observe(viewer)
        .objects
        .iter()
        .any(|object| object.id == card)
}

fn resolve(game: &mut Game, caster: Player, spell: CardId, target: Option<Target>) {
    reach(game, |g| {
        g.state.pending == Pending::Priority && g.semantic_actor() == Some(caster)
    });
    game.state.players[caster.index()].mana = [20; 6];
    cast(game, spell, target);
    settle(game);
}

#[test]
fn next_actual_combat_controls_decisions_and_information_for_only_that_phase() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &COMBAT_CONTROL)]);
    for controller in [Player::P0, Player::P1] {
        let target = controller.other();
        let mut game = scenario(controller);
        let control = put(&mut game, controller, "Opt", Zone::Hand);
        let secret = put(&mut game, target, "Grizzly Bears", Zone::Hand);
        let attacker = put(&mut game, target, "Goblin Piker", Zone::Battlefield);
        resolve(&mut game, controller, control, Some(Target::Player(target)));
        assert_eq!(
            game.observe(controller)
                .player_control
                .unwrap()
                .pending_combat[target.index()],
            Some(controller)
        );
        reach(&mut game, |g| priority(g, target, Step::Main1));
        assert_eq!(game.actor(), Some(target));
        assert!(!can_see(&game, controller, secret));
        reach(&mut game, |g| priority(g, target, Step::BeginCombat));
        assert!(can_see(&game, controller, secret));
        assert!(can_see(&game, target, secret));
        assert_eq!(game.actor(), Some(controller));
        assert_eq!(game.semantic_actor(), Some(target));
        reach(&mut game, |g| g.state.pending == Pending::Attackers);
        let attack = Action::Attack { card: attacker };
        let view = game.observe(controller);
        let choice = view
            .actions
            .iter()
            .position(|action| *action == attack)
            .unwrap();
        let checkpoint = game.snapshot();
        assert!(game.apply(target, attack.clone()).is_err());
        assert_eq!(game.snapshot(), checkpoint);
        let mut raw = game.clone();
        let mut indexed = game.clone();
        let mut restored = game;
        act(&mut raw, attack.clone());
        indexed
            .apply_index(controller, view.revision, choice)
            .unwrap();
        restored.restore(&checkpoint).unwrap();
        act(&mut restored, attack);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.snapshot(), restored.snapshot());
        for child in [&mut raw, &mut indexed, &mut restored] {
            act(child, Action::FinishAttackers);
            reach(child, |g| priority(g, target, Step::Main2));
            assert_eq!(child.actor(), Some(target));
            assert_eq!(child.state.active, target);
            assert!(!can_see(child, controller, secret));
        }
    }
}

#[test]
fn ending_the_turn_before_combat_preserves_control_for_the_next_actual_combat() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &COMBAT_CONTROL)]);
    let controller = Player::P0;
    let target = controller.other();
    let mut game = scenario(controller);
    let control = put(&mut game, controller, "Opt", Zone::Hand);
    let end_turn = put(&mut game, target, "Time Stop", Zone::Hand);
    resolve(&mut game, controller, control, Some(Target::Player(target)));
    reach(&mut game, |g| priority(g, target, Step::Main1));
    let skipped = game.state.turn;
    resolve(&mut game, target, end_turn, None);
    assert_eq!(
        game.observe(controller)
            .player_control
            .unwrap()
            .pending_combat[target.index()],
        Some(controller)
    );
    reach(&mut game, |g| priority(g, target, Step::BeginCombat));
    assert!(game.state.turn > skipped);
    assert_eq!(game.actor(), Some(controller));
}

#[test]
fn later_player_control_wins_only_during_the_overlapping_duration() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &COMBAT_CONTROL),
        (named("Negate"), &TURN_CONTROL),
    ]);
    let opponent = Player::P0;
    let target = opponent.other();
    for combat_is_later in [false, true] {
        let mut game = scenario(opponent);
        let combat = put(&mut game, opponent, "Opt", Zone::Hand);
        let own_turn = put(&mut game, target, "Negate", Zone::Hand);
        let target_action = Some(Target::Player(target));
        if combat_is_later {
            resolve(&mut game, target, own_turn, target_action);
            resolve(&mut game, opponent, combat, target_action);
        } else {
            resolve(&mut game, opponent, combat, target_action);
            resolve(&mut game, target, own_turn, target_action);
        }
        reach(&mut game, |g| priority(g, target, Step::Main1));
        assert_eq!(game.actor(), Some(target));
        reach(&mut game, |g| priority(g, target, Step::BeginCombat));
        assert_eq!(
            game.actor(),
            Some(if combat_is_later { opponent } else { target })
        );
        reach(&mut game, |g| priority(g, target, Step::Main2));
        assert_eq!(game.actor(), Some(target));
    }
}

#[test]
fn each_turn_control_effect_inserts_a_turn_after_the_next_actual_controlled_turn() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &TURN_CONTROL_WITH_FOLLOW_UP),
        (named("Giant Growth"), &EXTRA_TURN),
        (named("Negate"), &SKIP_TURN),
    ]);
    for (controller, skip) in [(Player::P0, false), (Player::P1, true)] {
        let target = controller.other();
        let mut game = scenario(controller);
        let first = put(&mut game, controller, "Opt", Zone::Hand);
        let second = put(&mut game, controller, "Opt", Zone::Hand);
        let extra = put(&mut game, controller, "Giant Growth", Zone::Hand);
        let secret = put(&mut game, target, "Grizzly Bears", Zone::Hand);
        if skip {
            put(
                &mut game,
                controller,
                "Edgar, King of Figaro",
                Zone::Battlefield,
            );
            let skip_spell = put(&mut game, controller, "Negate", Zone::Hand);
            resolve(
                &mut game,
                controller,
                skip_spell,
                Some(Target::Player(target)),
            );
            assert_eq!(
                game.observe(target).players[target.index()].turns_to_skip,
                1
            );
        }
        resolve(&mut game, controller, first, Some(Target::Player(target)));
        resolve(&mut game, controller, second, Some(Target::Player(target)));
        assert!(!can_see(&game, controller, secret));
        assert!(game.observe(controller).turn_schedule.is_none());
        assert_eq!(
            game.observe(controller)
                .player_control
                .unwrap()
                .pending_follow_up_turns[target.index()],
            2
        );
        reach(&mut game, |g| priority(g, target, Step::Main1));
        assert_eq!(game.semantic_actor(), Some(target));
        assert_eq!(game.actor(), Some(controller));
        assert!(can_see(&game, controller, secret));
        let schedule = game.observe(controller).turn_schedule.unwrap();
        assert!(schedule.current.is_none());
        assert_eq!(
            schedule
                .pending
                .iter()
                .map(|turn| turn.player)
                .collect::<Vec<_>>(),
            [target, target]
        );

        let checkpoint = game.snapshot();
        let view = game.observe(controller);
        let index = view
            .actions
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        let mut restored = game;
        act(&mut raw, Action::Pass);
        indexed
            .apply_index(controller, view.revision, index)
            .unwrap();
        restored.restore(&checkpoint).unwrap();
        act(&mut restored, Action::Pass);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.snapshot(), restored.snapshot());

        for game in [&mut raw, &mut indexed, &mut restored] {
            resolve(game, controller, extra, None);
            for player in [controller, target, target, controller] {
                let previous = game.state.turn;
                reach(game, |g| {
                    g.state.turn > previous && g.state.step == Step::Main1
                });
                assert_eq!(game.state.active, player);
                assert_eq!(game.actor(), Some(player));
                assert!(!can_see(game, controller, secret));
            }
            assert!(game.observe(controller).turn_schedule.is_none());
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.snapshot(), restored.snapshot());
    }
}

#[test]
fn land_only_combat_keeps_its_own_place_in_the_inserted_phase_schedule() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &LAND_COMBAT),
        (named("Giant Growth"), &ORDINARY_COMBAT),
        (named("Negate"), &ANIMATE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let animate = put(&mut game, player, "Negate", Zone::Hand);
    let restricted = put(&mut game, player, "Opt", Zone::Hand);
    let ordinary = put(&mut game, player, "Giant Growth", Zone::Hand);
    resolve(&mut game, player, animate, Some(Target::Card(land)));
    reach(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: land });
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |g| priority(g, player, Step::EndCombat));
    assert!(game.object_view(land).tapped);
    resolve(&mut game, player, restricted, None);
    assert!(!game.object_view(land).tapped);
    resolve(&mut game, player, ordinary, None);
    let phases = game.observe(player).after_combat_phases.unwrap();
    assert_eq!(phases.len(), 2);
    assert!(!phases[0].land_creature_attackers_only);
    assert!(phases[1].land_creature_attackers_only);
    reach(&mut game, |g| g.state.pending == Pending::Attackers);
    assert!(
        game.legal_actions()
            .contains(&Action::Attack { card: bear })
    );
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |g| g.state.pending == Pending::Attackers);
    assert!(game.observe(player).land_creature_attackers_only);
    reject(&mut game, Action::Attack { card: bear });
    assert!(
        game.legal_actions()
            .contains(&Action::Attack { card: land })
    );
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |g| priority(g, player, Step::Main2));
    assert!(!game.observe(player).land_creature_attackers_only);
}

#[test]
fn ending_a_turn_discards_inserted_phases_before_cleanup_choices() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &LAND_COMBAT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.step = Step::EndCombat;
    let combat = put(&mut game, player, "Opt", Zone::Hand);
    let end_turn = put(&mut game, player, "Time Stop", Zone::Hand);
    for _ in 0..8 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    resolve(&mut game, player, combat, None);
    assert_eq!(game.observe(player).additional_combats, 1);
    cast(&mut game, end_turn, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Discard);
    let view = game.observe(player);
    assert_eq!(view.additional_combats, 0);
    assert!(view.after_combat_phases.is_none());
    assert!(!view.land_creature_attackers_only);
}

#[test]
fn player_fork_uses_external_controller_and_keeps_the_outside_pool_private() {
    use Player::{P0, P1};
    let control = named("Opt");
    let _rules = fixture_rules::activate(&[(control, &COMBAT_CONTROL)]);
    let mut decks = [vec![Card::Island; 8], vec![Card::Plains; 8]];
    decks[0][0] = control;
    let pool = |secret| OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![], vec![secret]],
    };
    let mut live = SearchGame::new_with_outside(
        Config {
            decks: decks.clone(),
            seed: 7,
            starting_player: P0,
            deck_rules: DeckRules::Freeform,
        },
        pool(Card::Swamp),
    )
    .unwrap();
    // Any ordering which deals the seven observed cards is compatible.
    let opening = live.game().observe(P0);
    let mut order: Vec<usize> = (0..8).collect();
    order.sort_by_key(|id| opening.objects.iter().any(|o| o.id as usize == *id));
    assert!(opening.objects.iter().any(|o| o.card == control));
    for _ in 0..100 {
        let game = live.game();
        if game.actor() == Some(P0) && game.semantic_actor() == Some(P1) {
            break;
        }
        let menu = game.legal_actions();
        let idx = menu
            .iter()
            .position(|a| {
                matches!(
                    a,
                    Action::ChooseTarget {
                        target: Target::Player(P1)
                    }
                )
            })
            .or_else(|| {
                menu.iter()
                    .position(|a| matches!(a, Action::AnnounceCast { card: 0 }))
            })
            .unwrap_or_else(|| rustmage::policy::smoke_index(game, &menu));
        live.apply_index(game.actor().unwrap(), game.revision(), idx)
            .unwrap();
    }
    let rev = live.game().revision();
    assert_eq!(live.game().semantic_actor(), Some(P1));
    assert_eq!(live.search_position(P1, rev), Err(ForkError::WrongActor));
    let root = live.search_position(P0, rev).unwrap();
    let before = live.snapshot();
    let proposal = Hypothesis::new(decks, 29, vec![])
        .with_opening_order([order, (0..8).collect()])
        .with_outside(pool(Card::Mountain))
        .infer_opponent_actions();
    let mut branch = SearchGame::from_hypothesis(&root, proposal.clone(), 97).unwrap();
    let view = branch.game().observe(P0);
    assert!(
        view.objects
            .iter()
            .any(|o| o.owner == P1 && o.zone == Zone::Hand)
    );
    assert!(view.owned_outside.is_none());
    assert_eq!(
        branch.game().observe(P1).owned_outside.unwrap()[1],
        Some(vec![Card::Mountain])
    );
    assert_eq!(branch.apply(P1, Action::Pass), Err(Error::WrongActor));
    let mut concession = branch.clone();
    concession.apply(P1, Action::Concede).unwrap();
    assert_eq!(concession.game().outcome(), Some(Outcome::Winner(P0)));
    branch.apply_at(&root, Action::Pass).unwrap();
    for _ in 0..32 {
        let g = branch.game();
        if g.actor() == Some(P1) && g.state.step == Step::Main2 {
            break;
        }
        let actions = g.legal_actions();
        let idx = rustmage::policy::smoke_index(g, &actions);
        branch
            .apply_index(g.actor().unwrap(), g.revision(), idx)
            .unwrap();
    }
    assert_eq!(branch.game().actor(), Some(P1));
    assert_eq!(branch.game().state.step, Step::Main2);
    assert!(
        !branch
            .game()
            .observe(P0)
            .objects
            .iter()
            .any(|o| o.owner == P1 && o.zone == Zone::Hand)
    );
    assert_eq!(live.snapshot(), before);
}
