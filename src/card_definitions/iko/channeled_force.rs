pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                rule: object(1 | 64),
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::DrawScaled(PlayerSet::Targeted, AmountValue::ChosenX),
            Instruction::SelectGroup(1),
            Instruction::DamageScaled(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::DiscardXCards(None),
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
