pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 2,
                    exclude: 0,
                    subtype: Some("Island"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            ),
            Instruction::discard(2),
        ],
    ),

    ..CardRules::EMPTY
};
