// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::damage(2),
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
        ],
    ),
    ..CardRules::EMPTY
};
