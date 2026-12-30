const fn subtype_count(subtype: &'static str) -> AmountValue {
    AmountValue::Stat(StatValue::Count(CountFilter {
        subtype: Some(subtype),
        ..CountFilter::controlled(0)
    }))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility::attacks(&[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: subtype_count("Elf"),
                    remember: false,
                },
            ),
            Instruction::Draw(PlayerSet::Controller, subtype_count("Wolf")),
        ]),
    ],
    ..CardRules::EMPTY
};
