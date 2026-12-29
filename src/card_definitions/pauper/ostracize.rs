pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::RevealTargetHandChoose {
            kinds: 1,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
