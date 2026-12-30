pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ENCHANTMENT_KIND | PLANESWALKER_KIND)),
        &[Instruction::DestroyAndCreateForController {
            token: Card(5284),
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};
