pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            },
        ],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
