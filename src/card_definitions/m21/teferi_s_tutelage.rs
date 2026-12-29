pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1), Instruction::discard(1)]),
        TriggeredAbility {
            condition: TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::mill(PlayerSet::Targeted, 2)],
        },
    ],
    ..CardRules::EMPTY
};
