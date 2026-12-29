pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::in_your_graveyard(1),
        )))],
    }],
    ..CardRules::EMPTY
};
