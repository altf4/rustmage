pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::DealtDamage,
        }),
        program: &[Instruction::DESTROY],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
