const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(1)),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::Equip(EquipMode::Standard)],
        sorcery: true,
        ..ACTIVATION
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacks,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
