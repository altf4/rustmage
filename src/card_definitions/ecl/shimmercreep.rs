pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::DrainLife {
        amount: AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
        gain: DrainGain::SameAmount,
    }])],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
