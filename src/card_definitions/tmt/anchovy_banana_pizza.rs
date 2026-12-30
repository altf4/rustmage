pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility::FOOD],
    ..CardRules::EMPTY
};
