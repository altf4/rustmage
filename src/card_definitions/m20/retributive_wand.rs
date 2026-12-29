pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)),
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(5)],
    }],
    ..CardRules::EMPTY
};
