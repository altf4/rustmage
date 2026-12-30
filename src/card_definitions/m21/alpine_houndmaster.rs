pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::SearchTwoQualitiesToHand(&[
                SearchFilter::Name("Alpine Watchdog"),
                SearchFilter::Name("Igneous Cur"),
            ]),
        ]),
        TriggeredAbility::attacks(&[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::OtherAttackingCreatureCount),
            power: 1,
            toughness: 0,
        }]),
    ],
    ..CardRules::EMPTY
};
