pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::ChooseControlledPermanentToHand(SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            }),
        ],
    }],
    ..CardRules::EMPTY
};
