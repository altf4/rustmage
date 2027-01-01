//! Intervening conditions, per-object triggers and paid event information.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn order(game: &mut Game) {
    for _ in 0..12 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected trigger count");
}

fn start_attack(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn opposing_life_loss_last_turn_includes_payments_even_if_regained() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentLostLifeLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        for who in [p, p.other()] {
            spawn(&mut g, who, Card::GrizzlyBears, Zone::Battlefield);
        }
        let vampire = put(&mut g, p, "Shadowcloak Vampire", Zone::Battlefield);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: vampire,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 18);
        g.gain_life(p, 2);
        for _ in 0..2 {
            g.begin_step(Step::End);
            g.give_priority();
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(g.state.step, Step::Upkeep);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 20);
            assert_eq!(g.state.players[p.other().index()].life, 21);
        }
    }
}

#[test]
fn greatest_power_must_be_exclusively_controlled_at_both_checks() {
    const WATCH: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::ControlsAllGreatestPowerCreatures,
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[Instruction::gain_life(2)],
        )],
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &WATCH)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        spawn(&mut g, p, fixture, Zone::Battlefield);
        for _ in 0..2 {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let mut tied = g.clone();
        tied.add_counter(opposing, CounterKind::PlusOne, 1);
        for board in [&mut tied, &mut g] {
            board.begin_step(Step::BeginCombat);
            board.give_priority();
            board.prepare_triggers();
        }
        assert!(tied.state.stack.is_empty());
        assert_eq!(g.state.stack.len(), 1);
        let mut interrupted = g.clone();
        interrupted.add_counter(opposing, CounterKind::PlusOne, 1);
        settle(&mut interrupted);
        settle(&mut g);
        assert_eq!(interrupted.state.players[p.index()].life, 20);
        assert_eq!(g.state.players[p.index()].life, 22);
    }
}

#[test]
fn defending_player_subtype_checks_include_noncreature_kindred_and_use_live_flying() {
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksUnlessDefenderControlsSubtypes(&["Goblin"]),
            &[Instruction::damage_group(
                BattlefieldGroup::ControlledCreaturesWithoutKeyword {
                    players: PlayerSet::EventPlayer,
                    keyword: Keywords::FLYING,
                },
                AmountValue::Fixed(2),
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let card = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let ground = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, q, "Air Elemental", Zone::Battlefield);
    let kindred = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
    assert!(!g.is_creature(kindred) && g.has_subtype(kindred, "Goblin"));
    let mut blocked = g.clone();
    blocked.record_control(blocked.object_ref(kindred), q, None);
    for board in [&mut g, &mut blocked] {
        start_attack(board);
        act(board, Action::Attack { card });
        act(board, Action::FinishAttackers);
    }
    assert!(blocked.state.stack.is_empty());
    assert_eq!(g.state.stack.len(), 1);
    let mut interrupted = g.clone();
    interrupted.record_control(interrupted.object_ref(kindred), q, None);
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(ground).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(card).damage, 0);
    assert_eq!(g.object_view(flyer).damage, 0);
    assert_eq!(g.object_view(ground).damage, 2);
}

#[test]
fn emblem_counts_only_player_attacks_and_ground_defense_includes_walkers() {
    const EMBLEM: Card = Card::from_catalogue_id(5338);
    const REWARD: CardRules = CardRules {
        effect: Effect::Emblem,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::EachCreatureAttacksYou,
            &[
                Instruction::grow(Subject::Entering, 5, 5),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        )],
        ..CardRules::EMPTY
    };
    const DEFENSE: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::NonflyingCreatureAttacksYouOrPlaneswalker,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(1),
                remember_subtype: None,
            }],
        )],
        ..CardRules::EMPTY
    };
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DEFENSE), (EMBLEM, &REWARD)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        g.create_emblem(q, EMBLEM);
        spawn(&mut g, q, fixture, Zone::Battlefield);
        let ground = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let flyer = put(&mut g, p, "Air Elemental", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let siege = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let walker = put(&mut g, q, "Ajani, Caller of the Pride", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
        let battle = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
        g.set_counters(battle, Counters::of(CounterKind::Defense, 6));
        let defender = g.object_ref(battle);
        g.set_battle_protector(defender, q);
        start_attack(&mut g);
        act(&mut g, Action::Attack { card: ground });
        act(&mut g, Action::Attack { card: flyer });
        act(
            &mut g,
            Action::AttackBattle {
                card: siege,
                defender,
            },
        );
        let defender = g.object_ref(walker);
        act(
            &mut g,
            Action::AttackPlaneswalker {
                card: other,
                defender,
            },
        );
        act(&mut g, Action::FinishAttackers);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 4);
        let mut stale = g.clone();
        stale.move_object(ground, Zone::Exile);
        stale.move_object(ground, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, ground), (3, 3));
        assert_eq!(stale.object_view(ground).damage, 0);
        settle(&mut g);
        assert_eq!(stats(&g, ground), (8, 8));
        assert_eq!(stats(&g, flyer), (9, 9));
        assert_eq!(stats(&g, other), (2, 2));
        assert_eq!(stats(&g, siege), (2, 2));
        assert_eq!(
            [ground, flyer, other, siege].map(|id| g.object_view(id).damage),
            [1, 0, 1, 0]
        );
        assert!(g.keywords(flyer).contains(Keywords::TRAMPLE));
        assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
    }
}
