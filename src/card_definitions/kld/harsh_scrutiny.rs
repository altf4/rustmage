pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealTargetHandChoose {
                kinds: CREATURE_KIND,
                exile: false,
            },
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
