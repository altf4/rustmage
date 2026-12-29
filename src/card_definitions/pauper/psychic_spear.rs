pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealTargetHandDiscardMatching {
            count: 1,
            subtypes: &["Spirit", "Arcane"],
        }],
    ),
    ..CardRules::EMPTY
};
