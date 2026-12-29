pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
