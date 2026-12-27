pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(48)),
        &[
            Instruction::Destroy,
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
