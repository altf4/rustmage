// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::DestroyAndCreateForController {
            token: Card(5254),
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
