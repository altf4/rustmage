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
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::Sum(&[
                    StatValue::Count(OTHER_CAVES),
                    StatValue::Count(GRAVEYARD_CAVES),
                ]),
                minimum: 3,
            },
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AnimateSource(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: Some((3, 3)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            })],
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};
