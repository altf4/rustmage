// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            // Exclude lands, instants and sorceries from the revealed hand.
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND | INSTANT_OR_SORCERY,
            },
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
