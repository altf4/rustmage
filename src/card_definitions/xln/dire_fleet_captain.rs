// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Grow {
        subject: Subject::Source,
        amount: AmountValue::Stat(StatValue::OtherAttackingSubtypeCount("Pirate")),
        power: 1,
        toughness: 1,
    }])],
    ..CardRules::EMPTY
};
