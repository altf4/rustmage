const GRAVEYARD_CREATURES: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchColorsAtMostManaValue {
            colors: colors::BLACK,
            maximum: AmountValue::Stat(GRAVEYARD_CREATURES),
        }],
    ),
    ..CardRules::EMPTY
};
