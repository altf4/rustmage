pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::LoseLife(PlayerSet::Opponent, 3),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::DealtDamageThisTurn],
            },
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
