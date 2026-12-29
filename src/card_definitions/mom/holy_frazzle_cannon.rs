const ACTIVATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacks,
        &[
            Instruction::PutCountersOnAttackBearerAndSharedCreatureTypes {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    )],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(1)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Equip(EquipMode::Standard)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
