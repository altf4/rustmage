pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(2),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(5487), 2),
        ]),
        TriggeredAbility::attacks(&[
            Instruction::may(1),
            Instruction::affect_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    other: true,
                    attacking: true,
                    ..CreatureFilter::ANY
                }]),
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::SourcePower,
                    keywords: Keywords::NONE,
                },
            ),
        ]),
    ],
    ..CardRules::EMPTY
};
