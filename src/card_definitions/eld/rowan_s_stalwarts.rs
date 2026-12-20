pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchLibraryAndOrGraveyardToHand(
            SearchFilter::Name("Rowan, Fearless Sparkmage"),
        )],
    }],
    ..CardRules::EMPTY
};
