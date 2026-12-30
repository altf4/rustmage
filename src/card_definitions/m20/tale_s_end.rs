pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ABILITY,
            TargetRule::LegendarySpell,
        ])),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
