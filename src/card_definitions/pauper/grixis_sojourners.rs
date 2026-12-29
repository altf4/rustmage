pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfCycled,
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::may(1), Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::may(1), Instruction::EXILE],
        },
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
