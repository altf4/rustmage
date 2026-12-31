//! Event-specific controller references and declarations across zones and turns.
use crate::eld::{aim, branch};
use crate::support::*;
use Player::{P0, P1};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn finish_ordering(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
    assert!(!matches!(g.state.pending, Pending::OrderTriggers { .. }));
}
fn declare(g: &mut Game, attacks: &[Action]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for attack in attacks {
        act(g, attack.clone());
    }
    branch(g, Action::FinishAttackers);
    finish_ordering(g);
}
#[test]
fn each_attack_on_a_player_or_planeswalker_pays_attention_to_the_attackers_controller() {
    const DEFENSE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::CreatureAttacksYouOrPlaneswalker,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::EventObjectController, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DEFENSE)]);
    let mut g = scenario(P0);
    put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, P1, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let walker = g.object_ref(walker);
    let battle = spawn(
        &mut g,
        P0,
        Card::from_name("@fixture/siege-front").unwrap(),
        Zone::Battlefield,
    );
    g.add_counter(battle, CounterKind::Defense, 6);
    let battle = g.object_ref(battle);
    g.set_battle_protector(battle, P1);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, P0, "Grizzly Bears", Zone::Battlefield));
    declare(
        &mut g,
        &[
            Action::Attack { card: a },
            Action::AttackPlaneswalker {
                card: b,
                defender: walker,
            },
            Action::AttackBattle {
                card: c,
                defender: battle,
            },
        ],
    );
    assert_eq!(g.state.stack.len(), 2);
    for attacker in [a, b] {
        assert!(
            g.state
                .stack
                .iter()
                .any(|trigger| trigger.entering_object == Some(g.object_ref(attacker)))
        );
    }
    let mut changed = g.clone();
    changed.change_controller(changed.object_ref(a), P1);
    changed.move_object(a, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(
        [changed.state.players[0].life, changed.state.players[1].life],
        [19, 21]
    );
    settle(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [18, 22]);
}

#[test]
fn a_spell_targeting_a_permanent_retains_the_current_or_last_spell_controller() {
    const RETALIATE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(
                PlayerSet::RelatedStackController,
                2,
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETALIATE)]);
    for caster in [P0, P1] {
        let mut g = scenario(caster);
        let giant = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, caster, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(giant)));
        assert_eq!(g.state.stack.len(), 2);
        let mut changed = g.clone();
        changed.change_controller(changed.object_ref(spell), caster.other());
        let mut gone = changed.clone();
        let actor = gone.actor().unwrap();
        let counter = put(&mut gone, actor, "Negate", Zone::Hand);
        cast(&mut gone, counter, Some(Target::Spell(spell)));
        for other in [&mut changed, &mut gone] {
            settle(other);
            assert_eq!(other.state.players[caster.other().index()].life, 18);
            assert_eq!(other.state.players[caster.index()].life, 20);
        }
        assert_eq!(gone.object_view(giant).damage, 0);
        assert_eq!(changed.object_view(giant).damage, 2);
        settle(&mut g);
        assert_eq!(g.state.players[caster.index()].life, 18);
        assert_eq!(g.state.players[caster.other().index()].life, 20);
        assert_eq!(g.object_view(giant).damage, 2);
    }
}

#[test]
fn graveyard_arrivals_trigger_per_creature_card_and_exclude_battlefield_departures() {
    const HIT: &[Instruction] = &[const { Instruction::damage_players(PlayerSet::Opponent, 1) }];
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::BattlefieldDeparture(
                    DepartureRule::OTHER_CREATURE_DIES,
                ),
                targets: TargetPlan::NONE,
                program: HIT,
            },
            TriggeredAbility {
                condition: TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield,
                targets: TargetPlan::NONE,
                program: HIT,
            },
            TriggeredAbility {
                condition: TriggerCondition::CreatureCardLeavesYourGraveyard,
                targets: TargetPlan::NONE,
                program: HIT,
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCH)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    g.move_object(enemy, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    g.move_object(enemy, Zone::Exile);
    let cards =
        ["Bear Cub", "Grizzly Bears", "Shock"].map(|name| put(&mut g, P1, name, Zone::Library));
    g.mill_without_resolution_results(P1, 3);
    g.prepare_triggers();
    finish_ordering(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert!(
        cards
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    let own = put(&mut g, P0, "Bear Cub", Zone::Hand);
    g.discard_batch(&[own], None);
    g.prepare_triggers();
    settle(&mut g);
    g.move_object(own, Zone::Battlefield);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 15);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
}

#[test]
fn attack_based_cast_permission_survives_the_source_and_reopens_after_a_later_matching_attack() {
    const STEAL: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::OpponentHasMoreCardsInHand,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Opponent,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Remember,
                },
                Instruction::GrantExiled(ExileGrant {
                    payment: ExilePayment::AnyColor,
                    ..ExileGrant::cast(ExileWindow::AfterAttackingWith("Rogue"))
                }),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &STEAL)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let top = put(&mut g, P1, "Shock", Zone::Library);
    let hand = put(&mut g, P1, "Forest", Zone::Hand);
    let mut failed = g.clone();
    declare(&mut failed, &[Action::Attack { card: source }]);
    failed.move_object(hand, Zone::Graveyard);
    settle(&mut failed);
    assert_eq!(failed.object_view(top).zone, Zone::Library);
    declare(&mut g, &[Action::Attack { card: source }]);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    let announce = Action::AnnounceExile { card: top };
    reject(&mut g, announce.clone());
    g.move_object(source, Zone::Graveyard);
    for _ in 0..2 {
        g.begin_step(Step::End);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.state.active, P0);
    g.begin_step(Step::Main1);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, announce.clone());
    let rogue = put(&mut g, P0, "Merfolk Windrobber", Zone::Battlefield);
    declare(&mut g, &[Action::Attack { card: rogue }]);
    g.move_object(rogue, Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    branch(&mut g, announce);
    aim(&mut g, Target::Player(P1));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn graveyard_source_observes_each_opposing_creature_card_and_pays_to_return_only_itself() {
    const RETURNER: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::CreatureCardLeavesOpponentGraveyard,
            },
            &[
                Instruction::may_discard(1, 2),
                Instruction::If {
                    guard: StepGuard::SourceInYourGraveyard,
                    skip: 1,
                },
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURNER)]);
    let mut game = scenario(P0);
    let source = put(&mut game, P0, "Hill Giant", Zone::Graveyard);
    let inactive = put(&mut game, P0, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, P0, "Bear Cub", Zone::Graveyard);
    let [first, second, noncreature] = ["Bear Cub", "Grizzly Bears", "Shock"]
        .map(|name| put(&mut game, P1, name, Zone::Graveyard));
    let discard = put(&mut game, P0, "Forest", Zone::Hand);
    let events = game.move_objects_raw(&[own, first, second, noncreature], Zone::Exile);
    game.finish_zone_events(&events, &[]);
    game.prepare_triggers();
    finish_ordering(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert!(
        game.state
            .stack
            .iter()
            .all(|item| item.source.unwrap().object == game.object_ref(source))
    );
    for _ in 0..2 {
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(P0));
    assert!(game.observe(P1).effect_choice.is_none());
    assert_eq!(
        game.observe(P0).effect_choice.unwrap().candidates,
        [game.object_ref(discard)]
    );
    let action = Action::Discard { card: discard };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let snapshot = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    let mut indexed = game.clone();
    indexed.apply_index(P0, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    act(&mut stale, action.clone());
    let finish = |branch: &mut Game| {
        for _ in 0..10 {
            if branch.state.pending == Pending::Priority && branch.state.stack.is_empty() {
                return;
            }
            choose(branch, |action| {
                matches!(
                    action,
                    Action::Pass | Action::DeclineEffectPayment | Action::FinishEffectChoice
                )
            });
        }
        panic!("graveyard trigger fixture did not finish");
    };
    finish(&mut game);
    finish(&mut indexed);
    finish(&mut stale);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(inactive).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, action);
    finish(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
}
