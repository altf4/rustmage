pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardKinds {
                    any: 1,
                    excluded: 0,
                },
            ),
        ],
    }],
    ..CardRules::EMPTY
};
