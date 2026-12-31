pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::kinds(CREATURE_KIND)),
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    ..CardRules::EMPTY
};
