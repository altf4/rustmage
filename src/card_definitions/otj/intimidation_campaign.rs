pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
                Instruction::draw(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CommittedCrime,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        },
    ],
    ..CardRules::EMPTY
};
