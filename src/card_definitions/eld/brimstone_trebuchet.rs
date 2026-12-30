pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    activated: &[ActivatedAbility::tap(&[Instruction::damage_players(
        PlayerSet::Opponent,
        1,
    )])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Knight"])),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
