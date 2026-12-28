pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::RevealTargetHandChoose {
            kinds: 1,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
