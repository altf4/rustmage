pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::RevealTopToHandLoseManaValue(
                PlayerSet::Controller,
            )],
        ),
    ],
    extras: &CardExtras {
        offspring_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
