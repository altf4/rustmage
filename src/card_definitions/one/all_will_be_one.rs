const OPPOSING_DAMAGE_TARGET: TargetRule = TargetRule::Union(&[
    TargetRule::OPPONENT,
    TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CountersPlacedOnRecipientByYou,
        targets: one(OPPOSING_DAMAGE_TARGET),
        program: &[Instruction::damage_amount(
            AmountValue::CounterPlacementAmount,
        )],
    }],
    ..CardRules::EMPTY
};
