pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::Creature, 1, false)),
        ],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
