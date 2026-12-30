pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::HEXPROOF
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::CANT_BLOCK)
        .union(Keywords::CANT_BE_BLOCKED),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksAndIsUnblocked,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black],
                ))],
                1,
            ),
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
