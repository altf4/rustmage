use super::*;

const ENLIST: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnlistBonus,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveEnlistBonus],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockTaxWhileAttacking(1)],
    }],
    ..opener(100, 4)
};
const TAX: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..opener(2, 2)
};
const ORDINARY: CardRules = opener(2, 2);

pub(super) fn exercise(audit: &mut Audit) {
    super::hou_combat::exercise(audit);
    capped_chosen_source(audit);
    immediate_prevention_damage(audit);
    attacks_an_exact_planeswalker_next_turn(audit);
    colored_source(audit);
    all_recipient_source(audit);
    sacrifice_exact_declared_combatants(audit);
    defend_against_two_attackers(audit);
    defend_against_three_attackers(audit);
    trample_over_a_shared_blocker(audit);
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .other(&[STARTER, "Hill Giant", "Goblin Piker"])
        .rules("Grizzly Bears", &ENLIST)
        .rules("Bear Cub", &ORDINARY)
        .rules("Hill Giant", &TAX)
        .rules("Goblin Piker", &ORDINARY)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attacker = t.id("Grizzly Bears");
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.pick(|a| {
        matches!(
            a,
            Action::ChooseEnlist {
                contributor: Some(_)
            }
        )
    });
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.pick(|a| matches!(a, Action::PayAttackCost { .. }));
    t.until(K::Blockers);
    for name in ["Hill Giant", "Goblin Piker"] {
        t.act(Action::Block {
            blocker: t.id(name),
            attacker,
        });
    }
    t.act(Action::FinishBlockers);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.pick(|a| matches!(a, Action::PayBlockCost { .. }));
    t.until(K::Damage);
    let range = t.game().damage_assignment_range().unwrap();
    let assign = |amount| Action::AssignDamage {
        target: range.target,
        amount,
    };
    t.raw(assign(51), assign(range.maximum + 1));
    t.first(K::Damage);
    drop(t);

    let mut t = Deal::new(&["New Way Forward"]).start(audit);
    t.resolve("New Way Forward");
    t.first(K::DamageSource);
    drop(t);

    const UNTAP: CardRules = CardRules {
        entry: EntryTapped::Always,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
        }],
        ..ORDINARY
    };
    const DRAW: CardRules = spell(&[Instruction::draw(4)]);
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .rules("Opt", &DRAW)
        .rules("Grizzly Bears", &UNTAP)
        .begin(audit);
    t.until(K::UntapStepChoice);
    t.act(Action::ChooseOptional { accept: true });
    t.open();
    t.mana();
    t.resolve("Opt");
    t.until(K::Discard);
    t.first(K::Discard);
}

fn sacrifice_exact_declared_combatants(audit: &mut Audit) {
    const fn cost(kind: EffectChoiceKind) -> Instruction {
        Instruction::ChooseObjects {
            kind,
            players: PlayerSet::Targeted,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }
    }
    const fn sacrifice(program: &'static [Instruction]) -> CardRules {
        CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
                program,
            ),
            ..CardRules::EMPTY
        }
    }
    const DECLARED: CardRules = sacrifice(&[cost(EffectChoiceKind::SacrificeDeclaredCombatants)]);
    const CURRENT: CardRules = sacrifice(&[cost(EffectChoiceKind::SacrificeCurrentCombatant)]);
    for rules in [&DECLARED, &CURRENT] {
        let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Hill Giant"])
            .other(&[STARTER, "Opt"])
            .rules("Grizzly Bears", &ORDINARY)
            .rules("Bear Cub", &ORDINARY)
            .rules("Hill Giant", &ORDINARY)
            .rules("Opt", rules)
            .begin(audit);
        t.open();
        t.until(K::Attackers);
        for name in ["Grizzly Bears", "Bear Cub"] {
            t.act(Action::Attack { card: t.id(name) });
        }
        t.act(Action::FinishAttackers);
        t.act(Action::Pass);
        t.pick(|action| matches!(action, Action::ActivateMana { .. }));
        t.cast("Opt", Some(Target::Player(P0)));
        t.pass();
        assert_eq!(t.kind(), K::EffectChoice);
        let sacrifice = |name| Action::Sacrifice {
            object: t.game().object_ref(t.id(name)),
        };
        let good = sacrifice("Bear Cub");
        t.reject(sacrifice("Hill Giant"));
        t.act(good);
        assert_eq!(t.game().object_view(t.id("Bear Cub")).zone, Zone::Graveyard);
        assert_eq!(
            t.game().object_view(t.id("Grizzly Bears")).zone,
            Zone::Battlefield
        );
    }
}
fn defend_against_two_attackers(audit: &mut Audit) {
    const TWO: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
        }],
        ..opener(80, 8)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .other(&[STARTER, "Hill Giant"])
        .rules("Grizzly Bears", &ORDINARY)
        .rules("Bear Cub", &ORDINARY)
        .rules("Hill Giant", &TWO)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attackers = [t.id("Grizzly Bears"), t.id("Bear Cub")];
    for card in attackers {
        t.act(Action::Attack { card });
    }
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    let blocker = t.id("Hill Giant");
    for attacker in attackers {
        t.act(Action::Block { blocker, attacker });
    }
    t.act(Action::FinishBlockers);
    t.until(K::Damage);
    assert_eq!(t.game().actor(), Some(P1));
    let range = t.game().damage_assignment_range().unwrap();
    assert_eq!(range.source, t.game().object_ref(blocker));
    let assign = |amount| Action::AssignDamage {
        target: range.target,
        amount,
    };
    t.raw(assign(37), assign(range.maximum + 1));
    t.first(K::Damage);
}

fn defend_against_three_attackers(audit: &mut Audit) {
    const MANY: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(None)],
        }],
        ..opener(80, 8)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Goblin Piker"])
        .other(&[STARTER, "Hill Giant"])
        .rules("Grizzly Bears", &ORDINARY)
        .rules("Bear Cub", &ORDINARY)
        .rules("Goblin Piker", &ORDINARY)
        .rules("Hill Giant", &MANY)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attackers = [
        t.id("Grizzly Bears"),
        t.id("Bear Cub"),
        t.id("Goblin Piker"),
    ];
    for card in attackers {
        t.act(Action::Attack { card });
    }
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    let blocker = t.id("Hill Giant");
    for attacker in attackers {
        t.act(Action::Block { blocker, attacker });
    }
    t.act(Action::FinishBlockers);
    t.until(K::Damage);
    assert_eq!(t.game().actor(), Some(P1));
    let range = t.game().damage_assignment_range().unwrap();
    assert_eq!(range.source, t.game().object_ref(blocker));
    let assign = |amount| Action::AssignDamage {
        target: range.target,
        amount,
    };
    t.raw(assign(37), assign(range.maximum + 1));
    t.act(assign(0));
    let second = t.game().damage_assignment_range().unwrap();
    assert_eq!(second.maximum, 80);
    assert_ne!(second.target, range.target);
    t.first(K::Damage);
    if t.game().damage_assignment_range().is_some() {
        t.first(K::Damage);
    }
}

fn trample_over_a_shared_blocker(audit: &mut Audit) {
    const TRAMPLE: CardRules = CardRules {
        keywords: Keywords::TRAMPLE,
        ..opener(4, 6)
    };
    const TWO: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
        }],
        ..opener(1, 3)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .other(&[STARTER, "Hill Giant"])
        .rules("Grizzly Bears", &TRAMPLE)
        .rules("Bear Cub", &TRAMPLE)
        .rules("Hill Giant", &TWO)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attackers = [t.id("Grizzly Bears"), t.id("Bear Cub")];
    for card in attackers {
        t.act(Action::Attack { card });
    }
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    let blocker = t.id("Hill Giant");
    for attacker in attackers {
        t.act(Action::Block { blocker, attacker });
    }
    t.act(Action::FinishBlockers);
    t.until(K::Damage);
    let target = Target::Card(blocker);
    assert_eq!(t.game().damage_assignment_range().unwrap().minimum, 0);
    t.act(Action::AssignDamage { target, amount: 0 });
    assert_eq!(t.game().damage_assignment_range().unwrap().minimum, 3);
    t.act(Action::AssignDamage { target, amount: 3 });
    let defender = t.game().damage_assignment_range().unwrap();
    t.act(Action::AssignDamage {
        target: defender.target,
        amount: 0,
    });
    assert_eq!(t.game().state.players[P1.index()].life, 15);
}

fn capped_chosen_source(audit: &mut Audit) {
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[TargetSpec::one(TargetRule::Any)]),
            &[
                Instruction::PreventChosenSourceDamageToTarget {
                    group: 0,
                    amount: 3,
                },
                Instruction::gain_life(3),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .rules("Opt", &PREVENT)
        .rules("Grizzly Bears", &ORDINARY)
        .start(audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::DamageSource);
    let choice = t.game().observe(P0).damage_source_choice.unwrap();
    assert_eq!(choice.limit.unwrap().recipient.target, Target::Player(P1));
    assert!(t.game().observe(P1).damage_source_choice.is_none());
    let source = t.game().object_ref(t.id("Grizzly Bears"));
    t.act(Action::ChooseDamageSource { source });
    let observation = t.game().observe(P0);
    let limit = observation.chosen_source_shields.unwrap()[0].limit.unwrap();
    assert_eq!(limit.remaining, 3);
    assert_eq!(limit.recipient.target, Target::Player(P1));
    assert_eq!(t.game().state.players[P0.index()].life, 23);
}

fn colored_source(audit: &mut Audit) {
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextSourceDamageToController {
                color: Some(ChoiceColor::Green),
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Hill Giant"])
        .rules("Opt", &PREVENT)
        .rules("Grizzly Bears", &ORDINARY)
        .rules("Hill Giant", &ORDINARY)
        .start(audit);
    t.cast("Opt", None);
    t.pass();
    let choice = t.game().observe(P0).damage_source_choice.unwrap();
    let source = t.game().object_ref(t.id("Grizzly Bears"));
    assert_eq!(choice.candidates, vec![source]);
    assert_eq!(choice.required_color, Some(ChoiceColor::Green));
    assert!(t.game().observe(P1).damage_source_choice.is_none());
    t.act(Action::ChooseDamageSource { source });
    let shields = t.game().observe(P1).chosen_source_shields.unwrap();
    assert_eq!(shields[0].chosen, DamageSourceRef::Object(source));
    assert_eq!(shields[0].required_color, Some(ChoiceColor::Green));
}

fn all_recipient_source(audit: &mut Audit) {
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextSourceDamageToAll {
                color: ChoiceColor::Green,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Hill Giant"])
        .rules("Opt", &PREVENT)
        .rules("Grizzly Bears", &ORDINARY)
        .rules("Hill Giant", &ORDINARY)
        .start(audit);
    t.cast("Opt", None);
    t.pass();
    let choice = t.game().observe(P0).damage_source_choice.unwrap();
    let source = t.game().object_ref(t.id("Grizzly Bears"));
    assert!(choice.all_recipients);
    assert_eq!(choice.candidates, vec![source]);
    assert_eq!(choice.required_color, Some(ChoiceColor::Green));
    assert!(t.game().observe(P1).damage_source_choice.is_none());
    t.act(Action::ChooseDamageSource { source });
    let shields = t.game().observe(P1).chosen_source_shields.unwrap();
    assert_eq!(shields[0].chosen, DamageSourceRef::Object(source));
    assert_eq!(shields[0].required_color, Some(ChoiceColor::Green));
}

fn attacks_an_exact_planeswalker_next_turn(audit: &mut Audit) {
    const LOYALTY: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            starting_loyalty: 3,
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
            &[Instruction::RequireTargetsAttackSourcePlaneswalkerNextTurn],
        )],
        ..CardRules::EMPTY
    };
    let name = "Liliana, Dreadhorde General";
    let mut t = Deal::new(&[name])
        .other(&["Ornithopter"])
        .rules(name, &LOYALTY)
        .start(audit);
    t.resolve(name);
    t.main_phase(2);
    t.resolve("Ornithopter");
    t.main_phase(3);
    t.announce_ability(name, 0);
    t.target_card("Ornithopter");
    t.finish_payment();
    t.pass();
    t.main_phase(4);
    t.until(K::Attackers);
    assert_eq!(t.game().actor(), Some(P1));
    let card = t.id("Ornithopter");
    let defender = t.game().object_ref(t.id(name));
    t.reject(Action::FinishAttackers);
    t.reject(Action::Attack { card });
    t.act(Action::AttackPlaneswalker { card, defender });
    t.act(Action::FinishAttackers);
}

fn immediate_prevention_damage(audit: &mut Audit) {
    const REFLECT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventNextChosenSourceDamageAndDealToController],
        ),
        keywords: Keywords::LIFELINK,
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Shock", "Opt"])
        .rules("Opt", &REFLECT)
        .start(audit);
    t.cast("Shock", Some(Target::Player(P0)));
    let source = t.game().object_ref(t.id("Shock"));
    t.cast("Opt", None);
    t.pass();
    assert_eq!(t.kind(), K::DamageSource);
    t.act(Action::ChooseDamageSource { source });
    let shields = t.game().observe(P1).chosen_source_shields.unwrap();
    assert_eq!(
        shields[0].follow_up,
        Some(SourcePreventionFollowUp::DamageToSourceController)
    );
    t.pass();
    // Both spells are ours. The preventing spell itself deals the new hit,
    // so its lifelink applies even after the spell left the stack.
    assert_eq!(t.game().state.players[P0.index()].life, STARTING_LIFE);
    assert!(t.game().state.stack.is_empty());
    assert!(t.game().observe(P1).chosen_source_shields.is_none());
}

#[test]
fn optional_exile_of_a_blocking_opponent_reconstructs_its_event_and_link() {
    const BLADE: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::EquippedCreatureBlocksOrBecomesBlocked,
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileBlockingOpponentLinked(0),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            }],
        )],
        static_groups: &[StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCannotCastAbilityLinkedNames(
                0,
            )],
        }],
        activated: &[ActivatedAbility::equip(ManaCost::with_symbols(3, &[]))],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for decline in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears", "Short Sword"])
            .other(&["Bear Cub", "Hill Giant"])
            .rules("Short Sword", &BLADE)
            .rules("Grizzly Bears", &ORDINARY)
            .rules("Hill Giant", &ORDINARY)
            .rules("Bear Cub", &ORDINARY)
            .start(&mut audit);
        t.resolve("Short Sword");
        t.announce_ability("Short Sword", 0);
        t.target_card("Grizzly Bears");
        t.finish_payment();
        t.pass();
        t.until(K::Attackers);
        let attacker = t.id("Grizzly Bears");
        t.act(Action::Attack { card: attacker });
        t.act(Action::FinishAttackers);
        t.until(K::Blockers);
        for name in ["Hill Giant", "Bear Cub"] {
            t.act(Action::Block {
                blocker: t.id(name),
                attacker,
            });
        }
        t.act(Action::FinishBlockers);
        t.pass();
        assert_eq!(t.kind(), K::EffectChoice);
        t.reject(Action::SelectResolutionExile {
            object: t.game().object_ref(attacker),
        });
        if decline {
            t.act(Action::ChooseOptional { accept: false });
        } else {
            t.act(Action::SelectResolutionExile {
                object: t.game().object_ref(t.id("Bear Cub")),
            });
        }
        assert_eq!(
            t.game().observe(P1).ability_exile_links.len(),
            usize::from(!decline)
        );
    }
    audit.check(&[K::EffectChoice]);
}
