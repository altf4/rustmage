const fn tap_tokens(amount: u32) -> ActivationCost {
    ActivationCost {
        additional: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(amount),
            filter: SacrificeFilter {
                tokens: Some(true),
                ..SacrificeFilter::ANY
            },
        }),
        ..ActivationCost::ZERO
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[
        ActivatedAbility::untargeted(
            tap_tokens(2),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(tap_tokens(3), &[Instruction::draw(1)]),
        ActivatedAbility::untargeted(
            tap_tokens(4),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
