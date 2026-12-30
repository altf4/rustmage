pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Spirit"),
            },
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
