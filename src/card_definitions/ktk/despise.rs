pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::RevealTargetHandChoose {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
