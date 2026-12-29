pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            Keywords::TRAMPLE,
        )],
    }],
    ..CardRules::EMPTY
};
