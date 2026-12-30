pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::GainControlOfTokensWithSubtype("Rat")]),
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
            Instruction::draw(1),
        ]),
    ],
    ..CardRules::EMPTY
};
