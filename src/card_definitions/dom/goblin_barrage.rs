pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(4),
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::damage(4),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[
                    CostMatch::Kinds(ARTIFACT_KIND),
                    CostMatch::Subtype("Goblin"),
                ],
            },
            filter: SacrificeFilter::ANY,
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
