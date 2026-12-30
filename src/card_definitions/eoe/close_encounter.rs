// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(
            AmountValue::ChosenCostCreaturePower,
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ChooseControlledOrWarpedCreature,
            filter: SacrificeFilter::ANY,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
