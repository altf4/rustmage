pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::return_controlled(
            SacrificeFilter::ARTIFACT,
            None,
        )],
    }],
    ..CardRules::EMPTY
};
