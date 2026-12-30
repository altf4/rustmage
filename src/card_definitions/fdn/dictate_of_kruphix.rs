pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::Any,
        },
        &[Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
