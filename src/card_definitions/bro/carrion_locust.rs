pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[
            Instruction::IfTargetCardKinds {
                group: 0,
                kinds: 1,
                skip: 3,
            },
            Instruction::ExileGraveTargets,
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::ExileGraveTargets,
        ],
    }],
    ..CardRules::EMPTY
};
