pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND)),
        &[
            Instruction::Counter,
            Instruction::LoseLifeTargetController(1),
        ],
    ),
    ..CardRules::EMPTY
};
