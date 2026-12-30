pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Kinds(PERMANENT_KINDS),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
