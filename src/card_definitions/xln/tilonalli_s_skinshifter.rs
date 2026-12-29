pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Nonlegendary,
        }),
        program: &[Instruction::CopyTargetOntoSourceUntilEnd(
            &CopyExceptions::NONE,
        )],
    }],
    ..CardRules::EMPTY
};
