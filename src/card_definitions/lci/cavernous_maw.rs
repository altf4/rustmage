const OTHER_CAVES: CountFilter = CountFilter {
    subtype: Some("Cave"),
    other: true,
    ..CountFilter::controlled(0)
};
const GRAVEYARD_CAVES: CountFilter = CountFilter {
    zone: CountZone::Graveyard,
    other: false,
    cards_only: true,
    ..OTHER_CAVES
};
const MANA: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        MANA,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::Sum(&[
                    StatValue::Count(OTHER_CAVES),
                    StatValue::Count(GRAVEYARD_CAVES),
                ]),
                3,
            ),
            cost: ActivationCost::mana(generic(2)),
            program: &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};
