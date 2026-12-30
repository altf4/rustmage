pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Grow {
        subject: Subject::Source,
        amount: AmountValue::Stat(StatValue::OtherAttackingCreatureCount),
        power: 1,
        toughness: 0,
    }])],
    ..CardRules::EMPTY
};
