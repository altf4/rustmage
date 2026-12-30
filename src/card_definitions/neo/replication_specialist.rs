pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Blue],
                ))],
                1,
            ),
            Instruction::copy_tokens(Subject::Entering, 1),
        ],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
