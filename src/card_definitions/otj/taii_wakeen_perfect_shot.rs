pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness,
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::ZERO)
        },
        &[
            Instruction::ActivationX,
            Instruction::IncreaseControlledNoncombatDamageThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};
