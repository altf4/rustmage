use super::*;

const SUBTYPES: SearchFilter =
    SearchFilter::AnyOf(&[SearchFilter::Subtype("Elf"), SearchFilter::Subtype("Tyvar")]);
const WATCH: Instruction = Instruction::ScheduleAttackTriggerThisTurn { ability: 3 };
const SHRINK: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::DelayedControlledCreatureAttacksSubtypeAny(&["Elf"]),
    targets: one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: 1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }),
    program: &[Instruction::Grow {
        subject: Subject::Targets,
        power: -1,
        toughness: -1,
    }],
};
const CHAPTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
                Instruction::MayReturnGraveyardPermanentMatching(&SUBTYPES),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    subtype: Some("Elf"),
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )])],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[WATCH],
        },
        SHRINK,
    ],
    ..CardRules::EMPTY
};

#[test]
fn optional_elf_or_tyvar_return_uses_the_whole_postmill_graveyard_then_counters_the_current_cohort()
{
    let p = Player::P1;
    let saga = Card::from_name("Gadwick's First Duel").unwrap();
    let _scope = fixture_rules::activate(&[(saga, &CHAPTERS), (Card::GiantGrowth, &ADD_LORE)]);
    let mut g = scenario(p);
    let old = put(&mut g, p, "Tyvar, Jubilant Brawler", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Llanowar Elves", Zone::Graveyard);
    let mascot = put(&mut g, p, "Three Tree Mascot", Zone::Graveyard);
    let eyes = put(&mut g, p, "Morcant's Eyes", Zone::Battlefield);
    let changeling = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    let opposing_elf = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let invalid = put(&mut g, p, "Nameless Inversion", Zone::Library);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let milled = put(&mut g, p, "Llanowar Elves", Zone::Library);
    let source = spawn(&mut g, p, saga, Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    passes(&mut g);
    for id in [milled, invalid, bear] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let select = |g: &Game, id| Action::SelectGraveyardReturn {
        object: g.object_ref(id),
    };
    for id in [foreign, invalid, bear] {
        let a = select(&g, id);
        reject(&mut g, a);
    }
    let checkpoint = g.snapshot();
    for id in [old, mascot] {
        let mut branch = g.clone();
        let a = select(&branch, id);
        act(&mut branch, a);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
        if id == old {
            assert_eq!(branch.counter_count(id, CounterKind::Loyalty), 3);
        }
        assert_eq!(branch.object_view(milled).zone, Zone::Graveyard);
    }
    let mut replay = g.clone();
    act(&mut replay, Action::FinishGraveyardReturn);
    settle(&mut replay);
    assert_eq!(replay.object_view(milled).zone, Zone::Graveyard);
    replay.restore(&checkpoint).unwrap();
    let action = select(&g, milled);
    let ix = g.legal_actions().iter().position(|a| a == &action).unwrap();
    replay.apply_index(p, replay.revision(), ix).unwrap();
    act(&mut g, action);
    assert_eq!(replay.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(milled).zone, Zone::Battlefield);
    cast_lore(&mut g, p, source);
    settle(&mut g);
    for id in [eyes, changeling, milled] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert_eq!(g.counter_count(opposing_elf, CounterKind::PlusOne), 0);
    assert!(!g.object_view(eyes).is_creature());
    let late = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    assert_eq!(g.counter_count(late, CounterKind::PlusOne), 0);
    cast_lore(&mut g, p, source);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(
        g.observe(p).delayed_attack_this_turn[0].source.unwrap().id,
        source
    );
}

#[test]
fn each_controller_elf_declared_after_registration_triggers_independently_before_blocks() {
    const REGISTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ScheduleAttackTriggerThisTurn { ability: 0 }],
        ),
        triggers: &[SHRINK],
        ..CardRules::EMPTY
    };
    const ATTACKING_COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::CreateTargetCopyTappedAttacking],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _scope =
        fixture_rules::activate(&[(opt, &REGISTER), (Card::Counterspell, &ATTACKING_COPY)]);
    let registrar = Player::P0;
    for active in [registrar, registrar.other()] {
        let mut g = scenario(active);
        let mountain = put(&mut g, active, "Mountain", Zone::Battlefield);
        let islands = [0; 2].map(|_| put(&mut g, active, "Island", Zone::Battlefield));
        if active != registrar {
            act(&mut g, Action::Pass);
        }
        let spell = spawn(&mut g, registrar, opt, Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        let elf = put(&mut g, active, "Llanowar Elves", Zone::Battlefield);
        let changeling = put(&mut g, active, "Three Tree Mascot", Zone::Battlefield);
        let bear = put(&mut g, active, "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut g, active.other(), "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, active.other(), "Grizzly Bears", Zone::Battlefield);
        for _ in 0..16 {
            if g.state.pending == Pending::Attackers {
                break;
            }
            act(&mut g, Action::Pass);
        }
        for card in [elf, changeling, bear] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        if active != registrar {
            assert!(g.state.stack.is_empty() && g.state.pending_triggers.is_empty());
            continue;
        }
        let mut picked = 0;
        for _ in 0..12 {
            if g.state.pending == Pending::Priority && g.state.stack.len() == 2 {
                break;
            }
            let target = [first, second]
                .get(picked)
                .copied()
                .map(|id| Action::ChooseTarget {
                    target: Target::Card(id),
                });
            if let Some(a) = target.filter(|a| g.legal_actions().contains(a)) {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(elf),
                    },
                );
                act(&mut g, a);
                picked += 1;
            } else {
                choose(&mut g, |a| {
                    matches!(a, Action::PutTrigger { .. } | Action::FinishTargets)
                });
            }
        }
        assert_eq!(picked, 2);
        let mut captured: Vec<_> = g
            .state
            .stack
            .iter()
            .map(|packet| packet.entering_object.unwrap().card)
            .collect();
        captured.sort_unstable();
        assert_eq!(captured, vec![elf, changeling]);
        act(&mut g, Action::TapMana { card: mountain });
        let removal = spawn(&mut g, active, Card::Shock, Zone::Hand);
        cast(&mut g, removal, Some(Target::Card(elf)));
        settle(&mut g);
        assert_eq!(g.object_view(elf).zone, Zone::Graveyard);
        assert_eq!(g.object_view(first).power, 2);
        assert_eq!(g.object_view(second).power, 1);
        for card in islands {
            act(&mut g, Action::TapMana { card });
        }
        let copy = spawn(&mut g, active, Card::Counterspell, Zone::Hand);
        cast(&mut g, copy, Some(Target::Card(changeling)));
        passes(&mut g);
        if let Some(defender) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::ChooseEntryAttackingDefender { .. }))
        {
            act(&mut g, defender);
        }
        settle(&mut g);
        let token = g.controlled_token_ids(active).next().unwrap();
        assert!(g.state.attackers.iter().any(|a| a.card == token));
        assert_eq!(g.object_view(first).power, 2);
        assert_eq!(g.object_view(second).power, 1);
    }
}
