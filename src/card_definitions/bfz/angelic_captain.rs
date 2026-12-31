pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::Grow {
        subject: Subject::Source,
        amount: AmountValue::Stat(StatValue::OtherAttackingSubtypeCount("Ally")),
        power: 1,
        toughness: 1,
    }])],
    ..CardRules::EMPTY
};
