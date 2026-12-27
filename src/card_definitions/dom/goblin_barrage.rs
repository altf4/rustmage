pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(4),
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::Damage(4),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::Kinds(16), CostMatch::Subtype("Goblin")],
            },
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(PLANESWALKER_KIND as u8),
            ])),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
