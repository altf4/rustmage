pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 4),
        Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::MilledCardKinds {
                any: 1,
                excluded: 0,
            },
        ),
    ])],
    ..CardRules::EMPTY
};
