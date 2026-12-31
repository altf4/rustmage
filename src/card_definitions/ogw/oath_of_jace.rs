pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(3), Instruction::discard(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::Scry,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(
                    PLANESWALKER_KIND,
                ))),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
