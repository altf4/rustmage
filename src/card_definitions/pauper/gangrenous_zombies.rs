pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::ControlsSnowLandSubtype("Swamp")),
                ]),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Each),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    )],
    ..CardRules::EMPTY
};
