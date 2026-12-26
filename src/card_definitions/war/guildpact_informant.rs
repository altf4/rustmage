pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
