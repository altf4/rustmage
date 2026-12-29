pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        program: &[
            Instruction::EXILE,
            Instruction::SelectGroup(1),
            Instruction::connive(Subject::Targets, 1),
        ],
    }],
    ..CardRules::EMPTY
};
