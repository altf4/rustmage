pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealTargetHandChoose {
            kinds: 17,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
