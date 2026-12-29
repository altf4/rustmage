pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::CreateCopyWithExceptionsAndDelayedSacrifice(
            CopyExceptions {
                add_keywords: Keywords::HASTE,
                ..CopyExceptions::NONE
            },
        )],
    )],
    ..CardRules::EMPTY
};
