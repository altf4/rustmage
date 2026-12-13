//! Exact power changes, entry-time creature types, and private attacking entries.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ACTIVATE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        colored: [0, 0, 0, 1, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const POWER: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    activated: &[
        ActivatedAbility {
            program: &[Instruction::GrowSourceWithPowerReflexive {
                power: 1,
                toughness: 0,
                threshold: 20,
                ability: 0,
            }],
            ..ACTIVATE
        },
        ActivatedAbility {
            program: &[Instruction::GrowSourceWithPowerReflexive {
                power: 0,
                toughness: 1,
                threshold: 20,
                ability: 0,
            }],
            ..ACTIVATE
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(20)],
    }],
    ..CardRules::EMPTY
};
const ENTERED: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ACTIVATE.cost
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageScaled(
            AmountValue::SubtypeEntriesThisTurn("Goblin"),
        )],
        ..ACTIVATE
    }],
    ..CardRules::EMPTY
};
const DRAGON: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandCreatureSubtypeAttacking("Dragon")],
    }],
    ..CardRules::EMPTY
};
const ZOMBIE: Card = Card::from_catalogue_id(5258);
const WIGHT: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(1)],
        ..ACTIVATE
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DamagedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokens {
                token: ZOMBIE,
                amount: 1,
                tapped: true,
            },
            Instruction::ExileEventGraveyardCard,
        ],
    }],
    ..CardRules::EMPTY
};
const MANTICORE: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(g: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(g, Action::ChooseTarget { target });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(g, Action::FinishTargets);
        }
    }
    pay(g);
}
fn compare_choice(g: &mut Game, action: Action) {
    let checkpoint = g.snapshot();
    let revision = g.revision();
    let player = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut branch = g.clone();
    branch.apply_index(player, revision, index).unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&checkpoint).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}
#[test]
fn exact_power_reflexive_is_caused_only_by_the_resolving_pump() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &POWER)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.add_counter(source, CounterKind::PlusOne, 13);
        activate(&mut g, source, 0, None);
        let mut blink = g.clone();
        blink.move_object(source, Zone::Exile);
        blink.move_object(source, Zone::Battlefield);
        passes(&mut blink);
        assert_eq!(blink.stats(source).power, 6);
        assert!(blink.state.stack.is_empty());
        let mut increased = g.clone();
        increased.add_counter(source, CounterKind::PlusOne, 1);
        passes(&mut increased);
        assert_eq!(increased.stats(source).power, 21);
        assert!(increased.state.stack.is_empty());
        passes(&mut g);
        assert_eq!(g.stats(source).power, 20);
        compare_choice(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        activate(&mut g, source, 1, None);
        passes(&mut g);
        assert_eq!(g.stats(source).power, 20);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(source, Zone::Exile);
        passes(&mut g);
        assert_eq!(g.outcome(), Some(Outcome::Winner(p)));
    }
}
#[test]
fn goblin_damage_uses_entry_controller_and_historical_subtype_at_resolution() {
    let piker = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(piker, &ENTERED)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let lord = put(&mut g, p, "Goblin Piker", Zone::Hand);
        g.move_object(lord, Zone::Battlefield);
        g.state.objects[lord as usize].summoning_sick = false;
        let first = put(&mut g, p, "Goblin Boarders", Zone::Hand);
        g.move_object(first, Zone::Battlefield);
        g.change_controller(g.object_ref(first), p.other());
        g.move_object(first, Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Goblin Boarders", Zone::Hand);
        g.move_object(enemy, Zone::Battlefield);
        g.change_controller(g.object_ref(enemy), p);
        activate(&mut g, lord, 0, Some(Target::Player(p.other())));
        let mut same = g.clone();
        passes(&mut same);
        assert_eq!(same.state.players[p.other().index()].life, 18);
        let extra = put(&mut g, p, "Goblin Boarders", Zone::Hand);
        g.move_object(extra, Zone::Battlefield);
        g.move_object(extra, Zone::Hand);
        passes(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 17);
    }
}
#[test]
fn hand_subtype_selection_stays_private_and_the_creature_attacks_the_chosen_defender() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DRAGON)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let walker = put(
            &mut g,
            p.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        g.state.objects[walker as usize].counters.loyalty = 4;
        let wrong = put(&mut g, p, "Hill Giant", Zone::Hand);
        let right = put(&mut g, p, "Shivan Dragon", Zone::Hand);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        g.move_object(attacker, Zone::Graveyard);
        passes(&mut g);
        let invalid = g.object_ref(wrong);
        reject(&mut g, Action::PutHandCreature { object: invalid });
        assert!(
            !g.observe(p.other())
                .objects
                .iter()
                .any(|o| o.id == right || o.id == wrong)
        );
        let mut decline = g.clone();
        act(&mut decline, Action::DeclineHandEntry);
        assert_eq!(decline.object_view(right).zone, Zone::Hand);
        let chosen = g.object_ref(right);
        compare_choice(&mut g, Action::PutHandCreature { object: chosen });
        let defender = CombatDefender::Planeswalker(g.object_ref(walker));
        compare_choice(&mut g, Action::ChooseHandDefender { defender });
        assert!(g.object_view(right).tapped);
        assert!(
            g.state
                .attackers
                .iter()
                .any(|a| a.card == right && a.defender == Some(defender))
        );
        assert!(!g.state.attacked_this_turn.contains(&g.object_ref(right)));
    }
}

#[test]
fn a_previously_damaged_planeswalker_that_dies_as_a_creature_uses_its_graveyard_incarnation() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WIGHT), (bear, &MANTICORE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let walker = put(
            &mut game,
            player.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
        let other = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let hunter = put(&mut game, player, "Bear Cub", Zone::Hand);
        activate(&mut game, source, 0, Some(Target::Card(walker)));
        passes(&mut game);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
        assert!(!game.is_creature(walker));
        let exact = game.object_ref(walker);
        let mut noncreature = game.clone();
        noncreature.move_object(walker, Zone::Graveyard);
        noncreature.prepare_triggers();
        assert!(noncreature.state.stack.is_empty());
        game.apply_temporary_copy(
            exact,
            CopyRecipe::new(Card::HillGiant),
            CopyDeadline::Permanent,
        );
        assert!(game.is_creature(walker));
        cast(&mut game, hunter, None);
        passes(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        compare_choice(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(walker),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        passes(&mut game);
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(game.state.stack.len(), 1);
        let mut stale = game.clone();
        stale.move_object(walker, Zone::Hand);
        stale.move_object(walker, Zone::Graveyard);
        for (g, zone) in [(&mut game, Zone::Exile), (&mut stale, Zone::Graveyard)] {
            g.move_object(source, Zone::Graveyard);
            passes(g);
            assert_eq!(g.object_view(walker).zone, zone);
            let zombies: Vec<_> = g
                .observe(player.other())
                .objects
                .into_iter()
                .filter(|object| object.zone == Zone::Battlefield && object.card == ZOMBIE)
                .collect();
            assert_eq!(zombies.len(), 1);
            assert!(zombies[0].tapped);
        }
    }
}
