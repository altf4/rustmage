// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::ARTIFACT_OR_CREATURE,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
