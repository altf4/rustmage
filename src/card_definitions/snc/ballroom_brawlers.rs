pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            },
        ),
        program: &[Instruction::ChooseGrantKeywordsToSourceAndTargets(&[
            Keywords::FIRST_STRIKE,
            Keywords::LIFELINK,
        ])],
    }],
    ..CardRules::EMPTY
};
