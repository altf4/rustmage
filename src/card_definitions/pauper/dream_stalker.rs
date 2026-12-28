pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseControlledPermanentToHand(
            SacrificeFilter::ANY,
        )],
    }],
    ..CardRules::EMPTY
};
