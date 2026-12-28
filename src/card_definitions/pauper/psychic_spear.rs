pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::RevealTargetHandDiscardMatching {
            count: 1,
            subtypes: &["Spirit", "Arcane"],
        }],
    ),
    ..CardRules::EMPTY
};
