// Oracle and official Star Trek release notes; pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::DrainLife {
            amount: AmountValue::OpponentLifeLostThisTurn,
            gain: DrainGain::LifeLost,
        }],
    )],
    ..CardRules::EMPTY
};
