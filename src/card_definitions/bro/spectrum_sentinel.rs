pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::PROTECTION_MULTICOLORED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersOpponent(EntryPredicate::NonbasicLand),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
