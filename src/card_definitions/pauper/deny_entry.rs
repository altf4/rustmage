pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND)),
        &[
            Instruction::Counter,
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
