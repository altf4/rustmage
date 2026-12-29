pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Targets,
            amount: 1,
            exceptions: CopyExceptions::HASTE_AND_SACRIFICE,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
