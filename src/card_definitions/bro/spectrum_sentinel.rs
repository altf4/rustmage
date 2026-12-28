pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::PROTECTION_MULTICOLORED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersOpponent(EntryPredicate::NonbasicLand),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
