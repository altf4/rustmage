pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 12,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnToHand],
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
