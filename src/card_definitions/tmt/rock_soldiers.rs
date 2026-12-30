pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            },
        ),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
