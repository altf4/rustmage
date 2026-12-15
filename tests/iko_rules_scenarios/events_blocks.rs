//! Requirements and triggers are tied to the actual block pairs in this combat.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const REQUIRE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Creature,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 7,
                toughness: 7,
            },
            Instruction::RequireTargetBlock {
                attacker: 0,
                blocker: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const LIMIT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledMenaceRequiresThreeBlockers],
    }],
    ..CardRules::EMPTY
};
const SAC: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledKeywordCreatureBecomesBlocked(Keywords::MENACE),
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeBlockingEventAttacker,
            players: PlayerSet::EventPlayer,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
const BLOCKING: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Blocking,
                skip: 2,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn an_exact_requirement_excludes_alternatives_only_if_it_can_be_satisfied() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Shock").unwrap(), &REQUIRE)]);
    let p = Player::P0;
    for (optional, stale, impossible) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
        (true, false, false),
    ] {
        let mut g = scenario(p);
        let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let alternate = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        if optional {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(blocker),
                },
            );
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        if stale {
            g.move_object(blocker, Zone::Exile);
            g.move_object(blocker, Zone::Battlefield);
        }
        settle(&mut g);
        assert_eq!(stats(&g, attacker), (9, 9));
        assert_eq!(stats(&g, blocker), (2, 2));
        if impossible {
            g.add_counter(attacker, CounterKind::Menace, 1);
        }
        attack(&mut g, &[attacker, alternate]);
        let other = Action::Block {
            attacker: alternate,
            blocker,
        };
        if optional && !stale && !impossible {
            reject(&mut g, Action::FinishBlockers);
            reject(&mut g, other);
            act(&mut g, Action::Block { attacker, blocker });
        } else {
            act(&mut g, other);
        }
        act(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn menace_uses_a_live_minimum_of_three_with_zero_always_available() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIMIT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(attacker, CounterKind::Menace, 1);
    let blockers = [0; 3].map(|_| put(&mut g, p.other(), "Bear Cub", Zone::Battlefield));
    attack(&mut g, &[attacker]);
    let block = |i: usize| Action::Block {
        attacker,
        blocker: blockers[i],
    };
    let mut short = g.clone();
    short.move_object(blockers[2], Zone::Exile);
    reject(&mut short, block(0));
    let mut plain = short.clone();
    plain.move_object(provider, Zone::Exile);
    act(&mut plain, block(0));
    act(&mut plain, block(1));
    act(&mut plain, Action::FinishBlockers);
    act(&mut short, Action::FinishBlockers);
    for i in 0..3 {
        act(&mut g, block(i));
        if i < 2 {
            reject(&mut g, Action::FinishBlockers);
        }
    }
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), 3);
}

#[test]
fn one_trigger_per_menace_attacker_restricts_the_defender_to_current_blockers() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SAC)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let plain = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let [a, b, c] = [0; 3].map(|_| put(&mut g, p.other(), "Bear Cub", Zone::Battlefield));
    attack(&mut g, &[attacker, plain]);
    for (attacker, blocker) in [(attacker, a), (attacker, b), (plain, c)] {
        act(&mut g, Action::Block { attacker, blocker });
    }
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.stack.len(), 1);
    let mut none = g.clone();
    none.move_object(a, Zone::Exile);
    none.move_object(b, Zone::Exile);
    settle(&mut none);
    assert_eq!(none.object_view(c).zone, Zone::Battlefield);
    let mut one = g.clone();
    one.move_object(a, Zone::Exile);
    one.move_object(a, Zone::Battlefield);
    for game in [&mut g, &mut one] {
        act(game, Action::Pass);
        act(game, Action::Pass);
        assert_eq!(game.actor(), Some(p.other()));
        let unrelated = game.object_ref(c);
        reject(game, Action::Sacrifice { object: unrelated });
        reject(game, Action::DeclineEffectPayment);
        let chosen = game.object_ref(b);
        act(game, Action::Sacrifice { object: chosen });
        assert_eq!(game.object_view(b).zone, Zone::Graveyard);
        assert_eq!(game.object_view(a).zone, Zone::Battlefield);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn blocking_predicate_is_rechecked_on_resolution() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Shock").unwrap(), &BLOCKING)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    attack(&mut g, &[attacker]);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [8; 6];
    cast(&mut g, spell, Some(Target::Card(blocker)));
    let mut removed = g.clone();
    removed.remove_from_combat(blocker, removed.object_ref(blocker));
    settle(&mut removed);
    settle(&mut g);
    for game in [&removed, &g] {
        assert_eq!(stats(game, blocker), (4, 4));
    }
    assert_eq!(g.object_view(blocker).counters.get(CounterKind::PlusOne), 2);
    assert_eq!(
        removed
            .object_view(blocker)
            .counters
            .get(CounterKind::PlusOne),
        0
    );
}
