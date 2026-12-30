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
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
