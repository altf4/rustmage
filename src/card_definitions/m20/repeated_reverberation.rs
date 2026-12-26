pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorceryOrLoyalty { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedInstantSorceryOrLoyalty,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpellOrActivatedAbility { amount: 2 }],
    }],
    ..CardRules::EMPTY
};
