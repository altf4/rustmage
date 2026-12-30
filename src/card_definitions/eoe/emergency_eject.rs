pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::DestroyAndCreateForController {
            token: Card(5238),
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
