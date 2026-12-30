const fn artifact_taps(amount: u32) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::TapPermanents(amount),
        filter: SacrificeFilter {
            tokens: Some(false),
            ..SacrificeFilter::ARTIFACT
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(artifact_taps(1)),
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                1,
            ))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(artifact_taps(2)),
                ..ActivationCost::ZERO
            },
            &[Instruction::exile_and_play_this_turn(1)],
        ),
    ],
    ..CardRules::EMPTY
};
