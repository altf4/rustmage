pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::PLAYER,
            min: 2,
            max: 2,
        }),
        program: &[Instruction::RevealTargetTopsToHandLoseOtherManaValue],
    }],
    ..CardRules::EMPTY
};
