pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::MilledGraveyardCardKinds(2),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
