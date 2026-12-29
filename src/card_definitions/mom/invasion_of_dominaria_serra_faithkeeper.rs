pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(4),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
