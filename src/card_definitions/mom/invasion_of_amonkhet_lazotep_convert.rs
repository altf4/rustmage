pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Each, 3),
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
