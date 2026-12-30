pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::lose_and_gain_life(1), Instruction::draw(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CommittedCrime,
            &[
                Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
