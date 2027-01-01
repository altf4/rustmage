pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::kinds(0)),
        &[Instruction::mill(PlayerSet::Opponent, 1)],
    )],
    ..CardRules::EMPTY
};
