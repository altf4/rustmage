pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::CreaturePowerAtLeast(4)),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::loyalty(
        -1,
        one(TargetRule::PERMANENT),
        &[Instruction::Untap(Subject::Targets)],
    )],
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
