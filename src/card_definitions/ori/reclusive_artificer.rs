pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::damage_amount(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(ARTIFACT_KIND),
            ))),
        ],
    }],
    ..CardRules::EMPTY
};
