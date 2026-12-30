//! A fixed cohort grows and gains an actual combat-damage trigger through cleanup.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const STORM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[],
            effect: BattlefieldGroupEffect::GrantTrigger {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
                ability: 0,
            },
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        ),
        targets: one(TargetRule::permanent(
            16 | 32,
            TargetRelation::DefendingPlayer,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};

fn wait_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishBlockers
                    | Action::FinishAttackers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat did not reach its expected continuation");
}

fn choose_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn storm_uses_one_fixed_cohort_and_only_actual_damage_to_the_defended_planeswalker() {
    let def = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(def, &STORM)]);
    for player in [Player::P0, Player::P1] {
        let defender = player.other();
        let mut game = scenario(player);
        let attacking = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let transfer = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let opposing_walker = put(
            &mut game,
            defender,
            "Vivien, Arkbow Ranger",
            Zone::Battlefield,
        );
        game.add_counter(opposing_walker, CounterKind::Loyalty, 5);
        let opposing_artifact = put(&mut game, defender, "Mazemind Tome", Zone::Battlefield);
        let opposing_enchantment = put(
            &mut game,
            defender,
            "Moldervine Reclamation",
            Zone::Battlefield,
        );
        let own_artifact = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let opposing_creature = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let exact = game.object_ref(attacking);
        let recipe = game.copiable_recipe(exact);
        cast(&mut game, spell, None);
        settle(&mut game);

        let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let transferred = game.object_ref(transfer);
        game.record_control(transferred, player, None);
        assert_eq!(stats(&game, attacking), (4, 4));
        assert_eq!(stats(&game, late), (2, 2));
        assert_eq!(stats(&game, transfer), (3, 3));
        assert_eq!(game.copiable_recipe(exact), recipe);
        let grants = game.state.temporary_abilities.as_ref().unwrap();
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0].recipient, exact);

        let mut reentered = game.clone();
        reentered.move_object(attacking, Zone::Graveyard);
        reentered.move_object(attacking, Zone::Battlefield);
        assert_ne!(reentered.object_ref(attacking), exact);
        assert_eq!(stats(&reentered, attacking), (2, 2));
        assert!(
            reentered
                .state
                .temporary_abilities
                .as_ref()
                .is_none_or(|rows| {
                    rows.iter()
                        .all(|row| row.recipient != reentered.object_ref(attacking))
                })
        );
        let mut cleanup = game.clone();
        cleanup.finish_cleanup();
        assert_eq!(stats(&cleanup, attacking), (2, 2));
        assert!(
            cleanup
                .state
                .temporary_abilities
                .as_ref()
                .is_none_or(|rows| rows.is_empty())
        );

        game.begin_step(Step::BeginCombat);
        game.give_priority();
        wait_until(&mut game, |game| game.state.pending == Pending::Attackers);
        let walker = game.object_ref(opposing_walker);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: attacking,
                defender: walker,
            },
        );
        act(&mut game, Action::Attack { card: late });
        act(&mut game, Action::FinishAttackers);

        let mut prevented = game.clone();
        prevented.add_counter(opposing_walker, CounterKind::Shield, 1);
        wait_until(&mut prevented, |game| {
            game.state.step == Step::CombatDamage && game.state.pending == Pending::Priority
        });
        assert_eq!(
            prevented.counter_count(opposing_walker, CounterKind::Loyalty),
            5
        );
        assert!(prevented.state.stack.is_empty());

        wait_until(&mut game, |game| {
            matches!(game.state.pending, Pending::Targets { .. })
        });
        assert_eq!(game.semantic_actor(), Some(player));
        let announcement = game.state.announcing.as_ref().unwrap();
        let grant = announcement.item.attachment_trigger.as_ref().unwrap();
        assert_eq!(grant.recipient, exact);
        assert_eq!(grant.defender, Some(defender));
        assert_eq!(game.counter_count(opposing_walker, CounterKind::Loyalty), 1);
        reject(&mut game, choose_target(own_artifact));
        reject(&mut game, choose_target(opposing_creature));
        assert!(
            game.legal_actions()
                .contains(&choose_target(opposing_enchantment))
        );
        let checkpoint = game.snapshot();
        let destroy = choose_target(opposing_artifact);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == destroy)
            .unwrap();
        act(&mut game, destroy);
        let raw = game.snapshot();
        game.restore(&checkpoint).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);

        let mut changed = game.clone();
        changed.record_control(changed.object_ref(opposing_artifact), player, None);
        settle(&mut changed);
        assert!(changed.on_battlefield(opposing_artifact));

        settle(&mut game);
        assert_eq!(game.object_view(opposing_artifact).zone, Zone::Graveyard);
        assert!(game.on_battlefield(opposing_enchantment));
        assert!(game.on_battlefield(own_artifact));
    }
}
