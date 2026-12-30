pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::exactly(2, TargetRule::PLAYER),
        program: &[Instruction::RevealTargetTopsToHandLoseOtherManaValue],
    }],
    ..CardRules::EMPTY
};
