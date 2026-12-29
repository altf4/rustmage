pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealHandDiscard { excluded_kinds: 2 }],
    ),
    ..CardRules::EMPTY
};
