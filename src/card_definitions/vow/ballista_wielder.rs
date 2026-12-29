pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        one(TargetRule::Any),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(1),
                mode: DamageMode::Record(DamageRecord::Permanents),
            },
            Instruction::PreventDamagedCreaturesBlockingThisTurn,
        ],
    )],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
