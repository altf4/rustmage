pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileHandDraw,
        Instruction::GrantExiledResultPlay { next_turn: true },
    ])],
    ..CardRules::EMPTY
};
