pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::Madness,
            targets: TargetPlan::NONE,
            program: &[Instruction::OfferMadnessCast(ManaCost {
                generic: 3,
                colored: [0, 0, 0, 1, 0, 0],
            })],
        },
    ],
    ..CardRules::EMPTY
};
