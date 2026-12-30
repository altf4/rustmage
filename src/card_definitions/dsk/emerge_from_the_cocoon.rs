pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
