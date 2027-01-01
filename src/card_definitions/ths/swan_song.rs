pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(ENCHANTMENT_KIND | INSTANT_OR_SORCERY)),
        &[Instruction::CounterAndCreateForController {
            token: Card::from_catalogue_id(19855),
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
