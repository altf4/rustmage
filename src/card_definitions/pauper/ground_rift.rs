pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    triggers: &[TriggeredAbility::STORM],
    ..CardRules::EMPTY
};
