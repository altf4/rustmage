pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::If {
                guard: StepGuard::OpponentLostLife,
                skip: 2,
            },
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::Skip(1),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
