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

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::Sum(&[
                    StatValue::Count(OTHER_CAVES),
                    StatValue::Count(GRAVEYARD_CAVES),
                ]),
                3,
            ),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(2)),
                &[Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                        base: Some((3, 3)),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
