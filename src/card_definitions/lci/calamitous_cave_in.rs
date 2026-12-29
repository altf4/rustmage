const CONTROLLED_CAVES: CountFilter = CountFilter {
    subtype: Some("Cave"),
    ..CountFilter::controlled(0)
};
const GRAVEYARD_CAVES: CountFilter = CountFilter {
    zone: CountZone::Graveyard,
    cards_only: true,
    ..CONTROLLED_CAVES
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
            AmountValue::Stat(StatValue::Sum(&[
                StatValue::Count(CONTROLLED_CAVES),
                StatValue::Count(GRAVEYARD_CAVES),
            ])),
        )],
    ),
    ..CardRules::EMPTY
};
