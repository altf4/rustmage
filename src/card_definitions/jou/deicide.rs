pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ENCHANTMENT),
        &[Instruction::ExileTargetAndSearchControllerIfExiledSubtype(
            "God",
        )],
    ),
    ..CardRules::EMPTY
};
