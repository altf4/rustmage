const KEYWORDS: Keywords = Keywords::REACH.union(Keywords::VIGILANCE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[
                CreatureFilter {
                    tokens: Some(true),
                    ..CreatureFilter::OTHER_YOURS
                },
                CreatureFilter::OTHER_YOURS.with_subtype("Rabbit"),
            ]),
            CounterKind::PlusOne,
            1,
        ),
        Instruction::If {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 10),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
