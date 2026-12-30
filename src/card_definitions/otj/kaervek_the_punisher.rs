pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CommittedCrime,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Colors(colors::BLACK),
            },
        ),
        program: &[
            Instruction::ExileTargetCopyCastPaid,
            Instruction::IfOfferedCastDeclined { skip: 1 },
            Instruction::lose_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
