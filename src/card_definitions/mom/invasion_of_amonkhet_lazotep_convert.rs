pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 4,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Each, 3),
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
