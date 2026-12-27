const GRAVEYARD_CREATURES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    other: false,
    basic: false,
    cards_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchColorsAtMostManaValue {
            colors: 4,
            maximum: AmountValue::Stat(GRAVEYARD_CREATURES),
        }],
    ),
    ..CardRules::EMPTY
};
