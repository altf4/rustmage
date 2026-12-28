pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::SacrificeCostManaValueWithBonus(0),
            ),
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
