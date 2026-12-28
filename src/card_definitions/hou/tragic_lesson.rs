const LAND: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        count: 1,
        cost: AdditionalCost {
            kind: EffectChoiceKind::ReturnToHand,
            filter: SacrificeFilter {
                source_only: false,
                kinds: 2,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
                keywords: Keywords::NONE,
            },
        },
    }),
    ..ResolutionCost::FREE
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::MayPayCosts {
                costs: &[LAND],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Discard(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
