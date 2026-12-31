pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::ColorlessCreature),
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
