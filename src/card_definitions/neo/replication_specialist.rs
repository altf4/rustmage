pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Entering,
                amount: 1,
            },
        ],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
