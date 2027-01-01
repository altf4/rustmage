pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNontokenCreatureAttacks,
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5324),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            0,
            3,
        )],
    )],
    ..CardRules::EMPTY
};
