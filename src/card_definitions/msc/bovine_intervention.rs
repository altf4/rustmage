// Typed Oracle behavior; the provenance record pins the complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[Instruction::DestroyAndCreateForController {
            token: Card(5479),
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
