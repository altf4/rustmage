pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::DrainLife {
        amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Black)),
        gain: DrainGain::LifeLost,
    }])],
    ..CardRules::EMPTY
};
