// Source-audited direct typed definition; see the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::DoubleCounterKind {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
