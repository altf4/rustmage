pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(48)),
        &[
            Instruction::Destroy,
            Instruction::GainLife(PlayerSet::TargetController, 4),
        ],
    ),
    ..CardRules::EMPTY
};
