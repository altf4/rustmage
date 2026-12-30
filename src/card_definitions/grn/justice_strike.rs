pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::power_damage(&[0], 0)],
    ),

    ..CardRules::EMPTY
};
