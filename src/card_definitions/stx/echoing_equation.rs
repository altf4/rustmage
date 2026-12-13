pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[Instruction::CopyTargetToOtherControlledCreaturesNonlegendary],
    ),
    ..CardRules::EMPTY
};
