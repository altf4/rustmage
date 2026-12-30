pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::mill(PlayerSet::Targeted, 3),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::MilledGraveyardCardKinds(LAND_KIND),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
