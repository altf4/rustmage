pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::creature_you_control(),
                predicate: &TargetPredicate::OtherThanSource,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ChooseGrantKeywordsToSourceAndTargets(&[
            Keywords::FIRST_STRIKE,
            Keywords::LIFELINK,
        ])],
    }],
    ..CardRules::EMPTY
};
