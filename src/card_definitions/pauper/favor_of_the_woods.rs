pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],

    ..CardRules::EMPTY
};
