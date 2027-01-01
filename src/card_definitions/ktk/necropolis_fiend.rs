pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileXGraveyardCards,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::ActivationX,
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
                amount: AmountValue::ChosenX,
            },
        ],
    )],
    ..CardRules::EMPTY
};
