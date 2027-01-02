pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::DamagePlayers(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::damage_players(PlayerSet::Controller, 1),
        ],
    )],
    ..CardRules::EMPTY
};
