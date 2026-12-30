pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(3),
                mode: DamageMode::Record(DamageRecord::PermanentSubtype("Werewolf")),
            },
            Instruction::DestroyDamagedPermanents,
        ],
    )],
    ..CardRules::EMPTY
};
