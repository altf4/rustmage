// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::PROTECTION_BLUE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::Grow {
        subject: Subject::Source,
        amount: AmountValue::Stat(StatValue::OtherAttackingSubtypeCount("Goblin")),
        power: 2,
        toughness: 0,
    }])],
    ..CardRules::EMPTY
};
