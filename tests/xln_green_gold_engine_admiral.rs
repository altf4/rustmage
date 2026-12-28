//! A late Admiral uses the turn's distinct, actual Pirate combat sources.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ADMIRAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ControllerCombatDamagedByThreePirates,
        })),
        program: &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    }],
    ..CardRules::EMPTY
};

const DOUBLE_STRIKER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};

fn advance(game: &mut Game, step: Step) {
    for _ in 0..32 {
        if game.state.step == step {
            return;
        }
        if game.state.pending == Pending::Blockers {
            act(game, Action::FinishBlockers);
        } else {
            choose(game, |action| {
                matches!(action, Action::Pass | Action::AssignDamage { .. })
            });
        }
    }
    panic!("could not reach {step:?}");
}

#[test]
fn late_admiral_checks_three_distinct_pirate_sources_and_current_controller() {
    let admiral = Card::from_name("Brazen Freebooter").unwrap();
    let striker = Card::from_name("Goblin Trailblazer").unwrap();
    let _rules = fixture_rules::activate(&[(admiral, &ADMIRAL), (striker, &DOUBLE_STRIKER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, admiral, Zone::Hand);
    let striker = spawn(&mut game, player, striker, Zone::Battlefield);
    let pirate_two = put(&mut game, player, "Fathom Fleet Boarder", Zone::Battlefield);
    let pirate_three = put(&mut game, player, "Kitesail Corsair", Zone::Battlefield);
    let bolt = put(&mut game, player, "Lightning Strike", Zone::Hand);
    let treasure = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    let enemy_land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let own_creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for card in [striker, pirate_two, pirate_three] {
        game.state.objects[card as usize].summoning_sick = false;
    }

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance(&mut game, Step::Attackers);
    for card in [striker, pirate_two] {
        act(&mut game, Action::Attack { card });
    }
    let board = |mut combat: Game, third: Option<CardId>| {
        if let Some(card) = third {
            act(&mut combat, Action::Attack { card });
        }
        act(&mut combat, Action::FinishAttackers);
        advance(&mut combat, Step::Main2);
        combat.state.players[player.index()].mana = [8; 6];
        cast(&mut combat, bolt, Some(Target::Card(striker)));
        settle(&mut combat);
        assert_eq!(combat.object_view(striker).zone, Zone::Graveyard);
        cast(&mut combat, source, None);
        settle(&mut combat);
        combat
    };

    let mut two = board(game.clone(), None);
    assert_eq!(two.state.players[opponent.index()].life, 13);
    assert_eq!(
        two.observe(opponent)
            .players_combat_damaged_by_three_pirates,
        None
    );
    advance(&mut two, Step::End);
    assert_eq!(two.state.pending, Pending::Priority);
    assert_eq!(two.object_view(treasure).controller, opponent);

    let mut three = board(game, Some(pirate_three));
    assert_eq!(three.state.players[opponent.index()].life, 11);
    for viewer in [player, opponent] {
        assert_eq!(
            three
                .observe(viewer)
                .players_combat_damaged_by_three_pirates,
            Some([false, true]),
        );
    }
    advance(&mut three, Step::End);
    reject(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(enemy_land),
        },
    );
    reject(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(own_creature),
        },
    );
    act(
        &mut three,
        Action::ChooseTarget {
            target: Target::Card(treasure),
        },
    );
    if three.legal_actions().contains(&Action::FinishTargets) {
        act(&mut three, Action::FinishTargets);
    }
    settle(&mut three);
    assert_eq!(three.object_view(treasure).controller, player);
    assert_eq!(three.object_view(treasure).owner, opponent);
}
