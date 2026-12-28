pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Plains"),
                1,
                true,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
