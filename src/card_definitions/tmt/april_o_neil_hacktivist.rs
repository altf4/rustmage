// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::CastCardTypeCount,
        )],
    )],
    ..CardRules::EMPTY
};
