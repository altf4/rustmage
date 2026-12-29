// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfSubjectCanReceiveCounters {
                subject: Subject::Targets,
                skip: 3,
            },
            Instruction::may(2),
            Instruction::PaySubjectCounterPlacement {
                subject: Subject::Targets,
                player: PlayerSet::Controller,
                kind: CounterKind::Stun,
                amount: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::Stun, 1),
        ],
    )],
    ..CardRules::EMPTY
};
