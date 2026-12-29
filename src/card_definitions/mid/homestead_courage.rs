pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
