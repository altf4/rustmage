pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::controlled(1),
        )))],
    }],
    ..CardRules::EMPTY
};
