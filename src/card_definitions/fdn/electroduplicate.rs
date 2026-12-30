pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::copy_tokens_with(
            Subject::Targets,
            1,
            CopyExceptions::HASTE_AND_SACRIFICE,
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
