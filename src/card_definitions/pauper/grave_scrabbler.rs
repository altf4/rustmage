pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Madness,
            targets: TargetPlan::NONE,
            program: &[Instruction::OfferMadnessCast(ManaCost {
                generic: 1,
                colored: [0, 0, 1, 0, 0, 0],
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersMadnessPaid,
            targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
