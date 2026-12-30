const DESERT: CountFilter = CountFilter {
    subtype: Some("Desert"),
    ..CountFilter::controlled(0)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::CountUnion(&[
                DESERT,
                CountFilter {
                    zone: CountZone::Graveyard,
                    cards_only: true,
                    ..DESERT
                },
            ]),
            1,
        ),
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(1)],
        )
    }],
    ..CardRules::EMPTY
};
