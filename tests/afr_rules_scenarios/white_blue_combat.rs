//! Conditional combat abilities and rewards are evaluated against their exact recipients.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WARD_AND_DRAW: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalWard {
            condition: StatValue::SourceUntapped,
            ability: 0,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: ManaCost {
                    generic: 4,
                    ..ManaCost::ZERO
                },
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::DrawToHandSize {
                    players: PlayerSet::Controller,
                    size: 3,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
const ATTACK_REWARD: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackDeclared {
            minimum: 1,
            power_min: None,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        })),
        program: &[
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::TargetPermanentStat {
                    group: 0,
                    value: StatValue::OtherAttackingCreatureCount,
                },
                power: 1,
                toughness: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn attack(g: &mut Game, ids: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in ids {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn untapped_ward_is_on_the_source_only_and_remains_on_the_stack_after_it_taps() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WARD_AND_DRAW)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let other = spawn(&mut root, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let spell = put(&mut root, p, "Unsummon", Zone::Hand);
    let mut bystander = root.clone();
    cast(&mut bystander, spell, Some(Target::Card(other)));
    assert_eq!(bystander.state.stack.len(), 1);
    let mut tapped = root.clone();
    tapped.tap_objects_as(p.other(), &[source]);
    cast(&mut tapped, spell, Some(Target::Card(source)));
    assert_eq!(tapped.state.stack.len(), 1);
    cast(&mut root, spell, Some(Target::Card(source)));
    assert_eq!(root.state.stack.len(), 2);
    root.tap_objects_as(p.other(), &[source]);
    pass_pair(&mut root);
    assert_eq!(root.observe(p).resolution_payment.unwrap().cost.generic, 4);
    let point = root.snapshot();
    let mut paid = root.clone();
    let mut indexed = root.clone();
    drop(root);
    let decline = Action::DeclineResolutionMana;
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &decline)
        .unwrap();
    let mut raw = indexed.clone();
    act(&mut raw, decline);
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    assert_eq!(indexed.snapshot(), raw.snapshot());
    assert!(raw.on_battlefield(source));
    assert_eq!(raw.object_view(spell).zone, Zone::Graveyard);
    choose(&mut paid, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut paid);
    assert_eq!(paid.object_view(source).zone, Zone::Hand);
    paid.restore(&point).unwrap();
    assert_eq!(paid.snapshot(), point);
}

#[test]
fn damage_draw_recounts_the_hand_after_the_first_draw_including_replacements() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WARD_AND_DRAW)]);
    let p = Player::P1;
    for (starting, double, final_size) in [
        (0, false, 3),
        (2, false, 3),
        (3, false, 4),
        (0, true, 4),
        (2, true, 4),
    ] {
        let mut g = scenario(p);
        for _ in 0..starting {
            put(&mut g, p, "Island", Zone::Hand);
        }
        if double {
            put(&mut g, p, "Mr. Spock, Science Officer", Zone::Battlefield);
        }
        let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        attack(&mut g, &[source]);
        pass_pair(&mut g);
        act(&mut g, Action::FinishBlockers);
        pass_pair(&mut g);
        assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, source);
        settle(&mut g);
        assert_eq!(g.hand_count(p), final_size);
    }
}

#[test]
fn attack_reward_counts_the_other_current_attackers_relative_to_the_chosen_target() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &ATTACK_REWARD)]);
    let p = Player::P1;
    let mut root = scenario(p);
    spawn(&mut root, p, Card::Plains, Zone::Battlefield);
    let main = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let friend = spawn(&mut root, p, Card::GoblinPiker, Zone::Battlefield);
    let idle = spawn(&mut root, p, Card::GoblinPiker, Zone::Battlefield);
    let answer = put(&mut root, p, "Unsummon", Zone::Hand);
    attack(&mut root, &[main, friend]);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    while !root.legal_actions().contains(&pick(main)) {
        choose(&mut root, |a| matches!(a, Action::PutTrigger { .. }));
    }
    reject(&mut root, pick(idle));
    act(&mut root, pick(main));
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    let save = root.snapshot();
    let mut alone = root.clone();
    cast(&mut alone, answer, Some(Target::Card(friend)));
    pass_pair(&mut alone);
    assert_eq!(alone.object_view(friend).zone, Zone::Hand);
    settle(&mut alone);
    assert_eq!(alone.stats(main).power, 2);
    assert!(alone.keywords(main).contains(Keywords::DOUBLE_STRIKE));
    alone.restore(&save).unwrap();
    drop(root);
    settle(&mut alone);
    assert_eq!(
        (alone.stats(main).power, alone.stats(main).toughness),
        (3, 3)
    );
    assert!(!alone.keywords(friend).contains(Keywords::DOUBLE_STRIKE));
}
