pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HASTE,
        }],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
