pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(3))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::DamageRemember {
                amount: AmountValue::Fixed(3),
                record: DamageRecord::PermanentSubtype("Werewolf"),
            },
            Instruction::DestroyDamagedPermanents,
        ],
    )],
    ..CardRules::EMPTY
};
