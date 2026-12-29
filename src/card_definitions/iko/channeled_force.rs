pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::ChosenX),
            Instruction::SelectGroup(1),
            Instruction::damage_amount(AmountValue::ChosenX),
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
