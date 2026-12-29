const PROWESS: TriggeredAbility = TriggeredAbility::PROWESS;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(2),
            )])],
        ),
    ],
    ..CardRules::EMPTY
};
