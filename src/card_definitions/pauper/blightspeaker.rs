pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[
                    SearchFilter::Subtype("Rebel"),
                    SearchFilter::KindsManaValue {
                        kinds: PERMANENT_KINDS,
                        minimum: 0,
                        maximum: 3,
                    },
                ]),
                1,
                false,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
