pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorceryOrLoyalty { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedInstantSorceryOrLoyalty,
        &[Instruction::CopyCapturedSpellOrActivatedAbility { amount: 2 }],
    )],
    ..CardRules::EMPTY
};
