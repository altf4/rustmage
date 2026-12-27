pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::RevealTargetHandChoose {
            kinds: 17,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
