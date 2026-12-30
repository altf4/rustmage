pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::CreatureManaValueAtMost(3),
            other: false,
        }),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
