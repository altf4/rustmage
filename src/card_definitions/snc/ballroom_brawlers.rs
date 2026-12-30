pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::ChooseGrantKeywordsToSourceAndTargets(&[
            Keywords::FIRST_STRIKE,
            Keywords::LIFELINK,
        ])],
    }],
    ..CardRules::EMPTY
};
