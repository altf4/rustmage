pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Vampire"),
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    ..CardRules::EMPTY
};
