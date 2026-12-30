pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::ZERO),
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::ActivationX,
            Instruction::CopySourceFromGraveyardKeepingNameLegendaryAndActivation {
                blueprint_group: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
