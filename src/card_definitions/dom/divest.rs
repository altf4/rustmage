pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealTargetHandChoose {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
