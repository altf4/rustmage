const CAVES: CountFilter = CountFilter {
    subtype: Some("Cave"),
    ..CountFilter::controlled(0)
};
const LOOK: StatValue = StatValue::Sum(&[
    StatValue::Count(CAVES),
    StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        cards_only: true,
        ..CAVES
    }),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::Stat(LOOK)),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    }],
    ..CardRules::EMPTY
};
