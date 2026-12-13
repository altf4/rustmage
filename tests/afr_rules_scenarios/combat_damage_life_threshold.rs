use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const THRESHOLD: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLifeLostLessThan(8),
            event: &TriggerCondition::ControlledCreatureCombatDamageOpponentCohort,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::EventPlayer,
            AmountValue::OpponentLifeLossShortfall(8),
        )],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

// Cross the damage step through both public entry points and a restored branch.
fn attack(game: &mut Game, attackers: &[CardId]) {
    for _ in 0..8 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::FinishBlockers);
    act(game, Action::Pass);
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let index = view
        .actions
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(actor, view.revision, index).unwrap();
    act(game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(actor, view.revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.observe(actor).step, Step::CombatDamage);
}

#[test]
fn intervening_life_loss_condition_includes_all_dealers_in_the_current_combat_event() {
    let _fixture = fixture_rules::activate(&[(EMBLEM, &THRESHOLD)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut root = scenario(player);
        root.create_emblem(player, EMBLEM);
        for _ in 0..2 {
            let shock = put(&mut root, player, "Shock", Zone::Hand);
            cast(&mut root, shock, Some(Target::Player(opponent)));
            settle(&mut root);
        }
        act(&mut root, Action::Pass);
        let helix = put(&mut root, opponent, "Lightning Helix", Zone::Hand);
        cast(&mut root, helix, Some(Target::Player(player)));
        settle(&mut root);
        let before = &root.observe(player).players[opponent.index()];
        assert_eq!(
            (
                before.life,
                before.life_lost_this_turn,
                before.life_gained_this_turn
            ),
            (19, 4, 3)
        );
        let attacker = put(&mut root, player, "Bear Cub", Zone::Battlefield);
        let mana = put(&mut root, player, "Mountain", Zone::Battlefield);
        let response = put(&mut root, player, "Shock", Zone::Hand);
        for (ally, combat_loss, total_loss) in [
            ("Llanowar Elves", 3, 7),
            ("Grizzly Bears", 4, 8),
            ("Hill Giant", 5, 9),
        ] {
            let mut game = root.clone();
            let second = put(&mut game, player, ally, Zone::Battlefield);
            attack(&mut game, &[attacker, second]);
            let after = game.observe(opponent);
            assert_eq!(
                after.players[opponent.index()].life_lost_this_turn,
                total_loss
            );
            assert_eq!(
                after.players[opponent.index()].life,
                19 - combat_loss as i128
            );
            assert_eq!(after.stack.len(), usize::from(total_loss < 8));
            if total_loss < 8 {
                let trigger = &after.stack[0];
                assert_eq!(trigger.event_player, Some(opponent));
                assert_eq!(
                    trigger.damage_event,
                    Some(DamageTriggerView {
                        dealer: None,
                        player: opponent,
                        amount: combat_loss,
                        combat: true
                    })
                );
                let mut crossed = game.clone();
                act(&mut crossed, Action::TapMana { card: mana });
                cast(&mut crossed, response, Some(Target::Player(opponent)));
                settle(&mut crossed);
                let victim = &crossed.observe(player).players[opponent.index()];
                assert_eq!((victim.life, victim.life_lost_this_turn), (14, 9));
            }
            settle(&mut game);
            let result = game.observe(player);
            assert_eq!(
                result.players[opponent.index()].life_lost_this_turn,
                total_loss.max(8)
            );
        }
    }
}

#[test]
fn a_life_loss_replacement_can_cross_the_threshold_with_only_four_combat_damage() {
    let _fixture = fixture_rules::activate(&[(EMBLEM, &THRESHOLD)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut root = scenario(player);
    root.create_emblem(player, EMBLEM);
    let attackers =
        ["Bear Cub", "Grizzly Bears"].map(|name| put(&mut root, player, name, Zone::Battlefield));
    for doubled in [false, true] {
        let mut game = root.clone();
        if doubled {
            put(
                &mut game,
                player,
                "Bloodletter of Aclazotz",
                Zone::Battlefield,
            );
        }
        attack(&mut game, &attackers);
        let after = game.observe(opponent);
        assert_eq!(
            after.players[opponent.index()].life_lost_this_turn,
            if doubled { 8 } else { 4 }
        );
        assert_eq!(after.stack.len(), usize::from(!doubled));
        settle(&mut game);
        assert_eq!(game.observe(player).players[opponent.index()].life, 12);
    }
}
