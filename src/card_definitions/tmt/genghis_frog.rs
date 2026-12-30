pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Mutant",
        ]))),
        &[Instruction::create_tokens(Card(5278), 1)],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
