pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: PLANESWALKER_KIND,
                    exclude: 0,
                    subtype: Some("Jace"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
