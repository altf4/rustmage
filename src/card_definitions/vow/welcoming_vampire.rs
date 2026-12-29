pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::CreaturePowerAtMost(2),
            other: true,
        }),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
