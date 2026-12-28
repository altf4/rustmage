pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::power_damage(&[0], 0)],
    ),

    ..CardRules::EMPTY
};
