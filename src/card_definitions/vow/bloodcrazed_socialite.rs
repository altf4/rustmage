pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)]),
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::grow(Subject::Source, 2, 2),
        ]),
    ],
    ..CardRules::EMPTY
};
