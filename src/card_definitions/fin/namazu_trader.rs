pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::lose_life(1),
            Instruction::create_tokens(Card(5302), 1),
        ]),
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                1,
            ),
            Instruction::surveil(2),
        ]),
    ],
    ..CardRules::EMPTY
};
