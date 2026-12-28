const LAND: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        count: 1,
        cost: AdditionalCost {
            kind: EffectChoiceKind::ReturnToHand,
            filter: SacrificeFilter::LAND,
        },
    }),
    ..ResolutionCost::FREE
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::MayPayCosts {
                costs: &[LAND],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
