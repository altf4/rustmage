pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::TargetGroup(1),
                factor: 2,
            },
            Instruction::Skip(1),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnToHand,
            filter: SacrificeFilter::LAND,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
